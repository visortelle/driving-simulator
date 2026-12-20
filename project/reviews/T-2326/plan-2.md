# T-2326 plan 2: the game, its bridge and the recorded drives on Google's Android Emulator (arm64), with an isolated emulator and adb, per-tick fingerprints and scripts that run as written

## What changed from plan 1

Planned on 2026-12-13 with reads only. Nothing was installed, built, edited or written in the repository. This plan answers plan review 1 (`project/reviews/T-2326/plan-1.answer.json`, verdict revise).

- Every repository file:line below comes from a read in this session. All 46 files plan 1 cited still have the hashes plan 1 listed, the three sim-game pages T-2269 changed included, so plan 1 read them after those edits. All 57 files cited here were hashed again just before this handoff; the list is at the end.
- Godot citations are to `4.7.2-stable`. AOSP and emulator citations name their branch.
- **Every section is replaced in full. Append nothing from plan 1.**

### What the review kept

These stand as reviewed:
- the Homebrew SDK, read-only;
- API 34, once preflight confirms the packages and acceleration;
- the feature presets;
- app-private data staging;
- the separate rustup toolchain;
- the four ignore patterns.

API 36 and a 16 KB-page image stay optional follow-ups.

### The six disagreements

| # | Review item | Plan 2 | Where |
|---|---|---|---|
| 1 | Device isolation | A private adb server on its own loopback port, with its own `HOME` (so its keys stay there) and emulator scanning off. The emulator runs on console 5640 / adb 5641 and registers only with that server. Its serial is captured, then its AVD name, API and ABI are checked, each property with its own `getprop`. Every device command goes through one `-s <serial>` function. Run folders are unique on the Mac and on the device. The boot wait is bounded (300 s). Only our emulator PID(s) and our own server are stopped, never port 5037. No `adb root`. | 3.5 |
| 2 | The fingerprint verdict | Ordered whole-state hashes at **every tick** of one complete drive (`district-contact`: 4,335 ticks, traffic, a contact fault). Rows plus 60-tick samples plus final hashes for all 38 drives. For any other differing drive, the exact first divergence is found by checking every tick **from tick 1**. Final-only mismatches are searched for explicitly. Persistence is never assumed. | 4.2 |
| 3 | Stale evidence | Immutable inputs with a manifest and an id, and empty per-run outputs. The Android binary and the inputs are pushed explicitly and hash-checked on the device. Validity rules: every exit code 0, complete tick lists, well-formed finals, each cut's last row equal to its original's row. Equal failures are invalid. | 4.2, 3.5 |
| 4 | zsh commands that don't run | Every step is a POSIX `sh` file run as `/bin/sh <file>`. One assignment per line. Commands live in functions (`rcargo`, `adbp`, `dev`). `CARGO_TARGET_DIR` exists only inside `rcargo`. The build-id search reads the version (0.1.0) and matches 16 hex digits. | 2.4, 3.2, 3.5 |
| 5 | Frame time without samples | The mean ms per frame comes from the drawing check's own 90 timed frames, at both documented caps (30 and 120, `checks.md:83`), on the emulator and on the Mac. Each figure carries the rule-12 record. If drawing is blocked, the item is reported unmeasured. | 4.3 |
| 6 | The scan prints matches | `scan.py` never prints or writes matched text. It exits 0 when clean, 1 on a match and 2 on a scanner error. Preflight counts processes by name and never reads arguments. | 3.4, 2.5 |

### The missing list

| Item | Where |
|---|---|
| `LocalHome.inside()` keeps its computer meaning; the Android branch is limited to four exported checks, app-private folders and staged files. Positive case on the device. Mac refusal run with a fresh `HOME`. `paths.gd` tests the rule on made-up lists. `drive.md` is updated. | 3.1, 4.1, 4.4, 9 |
| `DataFolder` gets a contract on `drive.md`. The settings and controls contracts depend on it. Both pages are touched. | 3.1, 9 |
| A device district check exercises `main.gd:232-240` and the traffic file. The staged files are verified before every launch. | 3.1, 4.1, 3.5 |
| Comparator tests, 12 cases | 4.2 |
| R0 before C1. The picture procedure and both drawing caps on the Mac. | 4.4 |
| `links.code`, `links.tests`. Acceptance ticked only with evidence. External review before the handoff. | 6, 9 |
| `getprop` one name per call. Disk measured after the builds and the runs. | 3.5, 2.5 |
| The README's exception names the Mac comparison build. T-2294 for the macOS export. | 9 |
| Risks: adb home and keys, the partition flag, concurrent smoke runs, smoke failure handling, and the blocker route waiving nothing | 3.5, 2.5, 3.1, 5, 10 |

### Plan 1 facts corrected

- The build id covers:
  - the sources and manifests of sim-core and road-network;
  - the workspace manifest and lock file;
  - `build.rs`;
  - `rustc -V`.

  It does not cover every Rust file (`crates/sim-core/build.rs:1-7`).
- The crate version is 0.1.0 (`crates/sim-core/Cargo.toml:4`), not 0.0.0.
- The cut counts are 1,420 cuts and 5,395,920 ticks at 60, or 119 cuts and 526,800 ticks at 600, plus 86,725 per full pass.
- Rows and samples do not prove per-tick equality: the reviewer's horn experiment healed after one tick.
- Godot hides its first three FPS lines.
- Page sizes come from the tracker's own measure. The system model is within budget.
- "Tens of microseconds a tick" is `replay.rs:298`, not `:301`.
- The second documented drawing cap is 120, not 60.

### New beyond the review

- `tests/smoke.gd` saves its replay in a private temp folder, as `tests/instruments.gd:67-72` does. This ends the shared `local/replays/smoke.replay` (`checks.md:53-54`) and needs no path on Android. So 14 call sites change, not 16.
- There are six presets (game, paths, smoke, district, drawing at 30, drawing at 120). `--print-fps` is dropped.

## 1. Still needed, and the scope

**Verdict: still needed.** Nothing has been delivered, and nothing has overtaken it.

D-0166 (`project/decisions/D-0166.md:15`, `:107-108`) says to measure now "on an Android emulator of Claude's choice", with real phones after the first milestone. The task names Google's emulator and an arm64 Google APIs image (`project/work/T-2326.md:6`).

Nothing for Android exists yet:
- `game/driving_simulator.gdextension:10-13` lists only `macos.debug` and `macos.release`.
- There is no `game/export_presets.cfg`.
- There is no JDK, AVD or export template.
- The project's Godot home has an empty Java path (`local/godot-home/…/editor_settings-4.7.tres:314`, git-ignored). The review confirmed this (answer, verified[4], [5]).

**In scope:**
- One arm64 debug export of the game in six presets: the game and five check scenes. The bridge is cross-compiled.
- They are installed on Google's Android Emulator, image `system-images;android-34;google_apis;arm64-v8a` r14, under Hypervisor.Framework, once preflight confirms the packages and acceleration.
- On the emulator:
  - the paths, smoke and district checks;
  - the drawing check at both documented caps;
  - the game's menu.
- The 38 recorded drives (`data/scenarios`, 86,725 ticks) through a cross-built `sim-headless`:
  - for all 38: rows at every tick, and whole-state hashes at every 60th tick and at the end;
  - for one complete drive, `district-contact`: whole-state hashes at every tick.
- Frame times on the emulator. Each carries its command, machine, date, renderer, cap and GPU mode, and the label "not phone numbers".
- The platforms page and the Android guide.

**Out of scope:**
- Real phones, the iPhone, the iPad, Windows, the web, store accounts and buying devices (`project/tasks/T-2326.md:67`).
- Release builds and release signing.
- Packing the data into the APK.
- The Gradle build. It is a fall-back with a go only.
- Building a fall-back bridge.
- An x86_64 image.
- A runtime run on a 16 KB-page image or on API 36.
- Any change to a Rust file, including a hash flag for `sim-headless` (question 1).

**Acceptance** (`project/tasks/T-2326.md:61-63`):

| # | Acceptance | Covered by | Evidence |
|---|---|---|---|
| A1 | Export, install, start, smoke, or each blocker with its fall-back | 4.1, 5 | export and install logs, `SMOKE OK` line, `blockers.md` |
| A2 | Same state fingerprints as on the Mac, or the first tick that differs | 4.2 | the two per-tick lists of `district-contact`, plus coverage lists |
| A3 | Tools, versions, disk use, reproduction, frame times "not phone numbers" | 2, 4.3, 9 | the platforms page and the guide |

## 2. The setup

### 2.1 Folders and tools

The machine today: an Apple M4 Pro with 24 GiB and macOS 26.5.2. `df -g /` shows 39 GB free.

The folders, all outside the repository:

| Name | Path | Holds |
|---|---|---|
| `T` | `~/.local/share/driving-simulator/tools` | Godot already lives there (`driving-simulator/README.md:49`; `.gitignore:29-32`) |
| `EVID` | `~/.local/state/awsmdb-sim-extra/codex/T-2326` | the evidence |
| `GH` | `$T/android/godot-home` | Godot's `HOME` for the exports: its editor settings, templates and debug keystore |
| `AHOME` | `$T/android/home` | the `HOME` for adb and the emulator. `.android/` inside it holds the adb keys, the AVD and the emulator's settings. |

The tools:

| Tool | Version | Folder | Download | Flake or manual |
|---|---|---|---|---|
| Godot editor | 4.7.2 stable, official | `$T/godot-4.7.2/Godot.app`, run by `$T/godot` | already there | manual (README:49) |
| Export templates, Android files only | 4.7.2 stable | `$GH/Library/Application Support/Godot/export_templates/4.7.2.stable/` | `.tpz`, 1,281,349,702 B, checked against `SHA512-SUMS.txt`, deleted after unpacking three files | manual |
| JDK | Temurin 17.0.21.1+2, macOS aarch64. Java 17 is asked for by Godot's `config.gradle:14`, and needed by `apksigner`, `keytool` and `avdmanager`. | `$T/jdk-17.0.21.1+2` | 186,220,273 B, checked against Adoptium's SHA-256 | manual |
| Android SDK, read-only | Homebrew cask `android-commandlinetools` (see below) | `/opt/homebrew/share/android-commandlinetools` | 0 | manual |
| AVD `ds-api34-arm64` | the image above | `$AHOME/.android/avd` | 0 | manual |
| Rust for Android and for the comparison | rustup 1.29.0 (`~/.cargo/bin/rustup`) with its own `RUSTUP_HOME`. Toolchain 1.98.1, profile minimal, target `aarch64-linux-android`. | `$T/rustup` | 117,060,940 B: rustc 48,951,152, cargo 8,898,152, rust-std darwin 29,763,340, rust-std android 29,448,296 | manual |
| Build output | — | `driving-simulator/target/rustup/`, git-ignored by `target/` (`.gitignore:6`) | crates from the registry | — |

The SDK revisions, as preflight must find them:
- cmdline-tools 22.0;
- platform-tools 37.0.0;
- build-tools 35.0.0;
- emulator 36.5.11;
- NDK 26.1.10909125;
- image r14.

Downloads come to about 1.58 GB. The byte counts were read from the indexes on 2026-12-13, and each download is confirmed by its checksum.

**Disk use is measured, not estimated** (step 8). Plan 1's estimates serve only as a guide:
- templates 0.2-0.5 GB;
- JDK 0.3 GB;
- rustup 0.6 GB;
- `target/rustup` 2-4 GB;
- each APK about the debug `.so` plus the template;
- the AVD.

Stop rule: before each heavy step (templates, builds, exports, emulator, the drive sets), `df -k /` must show at least 20 GB free. If it doesn't, stop and report.

### 2.2 Why reuse the Homebrew SDK

The review kept this choice.
- Every package is there, and the licences are accepted.
- A dedicated SDK costs about 3.1 GB to download and 9-10 GB of disk.
- Nothing is written into it.

For a fresh machine, the guide gives this route, which is not run now:

```
sdkmanager --sdk_root=$T/android-sdk "platform-tools" "build-tools;35.0.0" "emulator" "ndk;26.1.10909125" "system-images;android-34;google_apis;arm64-v8a"
```

Download sizes from Google's index today:

| Package | Revision | Download |
|---|---|---|
| platform-tools | 37.0.3 | 16.6 MB |
| build-tools | 35.0.0 | 76.9 MB |
| emulator | 37.3.10 | 420.6 MB |
| NDK | r26b | 985.1 MB |
| image | r14 | 1,610.4 MB |

sdkmanager serves only the newest emulator and platform-tools. The guide says so.

### 2.3 Why a second Rust toolchain

- The flake's compiler is `pkgs.rustc` (`flake.nix:86`), which has no Android standard library.
- The flake also sets `RUSTC_WRAPPER=sccache` (`flake.nix:68-69`).
- The build id is `sim-core/<version>+<16 hex>` (`snapshot.rs:25-30`, `build.rs:32`). The hash covers:
  - the sources and manifests of sim-core and road-network;
  - the workspace manifest and lock file;
  - `build.rs`;
  - the compiler's `rustc -V` (`build.rs:1-7`, `:15-24`).

  It covers not the target machine, "so a build for a phone made by the same compiler keeps the id".
- The review recomputed the existing nix id with and without the nix compiler's "(built from a source tarball)" suffix (answer, verified[10]). So a nix build and a rustup build have different ids.
- The comparison therefore pairs a rustup Mac build with a rustup Android build, both made by one compiler, with one id.
- The nix Mac build is compared separately (4.2).
- Rejected:
  - `-Zbuild-std`;
  - mixing a rustup Android std with the nix rustc;
  - a nix cross toolchain, which changes the flake that D-0166 leaves alone (`D-0166.md:30-33`).

### 2.4 Scripts, not typed commands

Every step is a file under `project/reviews/T-2326/android/`, run as `/bin/sh <file>`. None is pasted into the session's zsh. The rules:
- one assignment per line;
- commands are held in functions, never in string variables;
- `set -eu`, except in the drive runner, which records each exit code itself;
- every output goes into the run's folder.

`env.sh` is sourced by every step and prints nothing:

```sh
REPO=$(cd "$(dirname "$0")/../../../.." && pwd)
SIM=$REPO/driving-simulator
T=$HOME/.local/share/driving-simulator/tools
EVID=$HOME/.local/state/awsmdb-sim-extra/codex/T-2326
SDK=/opt/homebrew/share/android-commandlinetools
NDK=$SDK/ndk/26.1.10909125
LLVM=$NDK/toolchains/llvm/prebuilt/darwin-x86_64/bin
BT=$SDK/build-tools/35.0.0
ADB_BIN=$SDK/platform-tools/adb
EMU_BIN=$SDK/emulator/emulator
JAVA_HOME=$T/jdk-17.0.21.1+2/Contents/Home
ANDROID_HOME=$SDK
ANDROID_SDK_ROOT=$SDK
AHOME=$T/android/home
ANDROID_USER_HOME=$AHOME/.android
ANDROID_AVD_HOME=$ANDROID_USER_HOME/avd
ANDROID_EMULATOR_HOME=$ANDROID_USER_HOME
GH=$T/android/godot-home
G=$T/godot
RUSTUP_HOME=$T/rustup
TC=$RUSTUP_HOME/toolchains/1.98.1-aarch64-apple-darwin
ADB_PORT=5137
EMU_PORT=5640
AVD=ds-api34-arm64
PKG=com.example.drivingsimulator
export JAVA_HOME ANDROID_HOME ANDROID_SDK_ROOT ANDROID_USER_HOME ANDROID_AVD_HOME ANDROID_EMULATOR_HOME RUSTUP_HOME
rcargo() {
  env -u RUSTC_WRAPPER -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS \
    CARGO_TARGET_DIR="$SIM/target/rustup" \
    RUSTC="$TC/bin/rustc" \
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LLVM/aarch64-linux-android29-clang" \
    CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384" \
    "$TC/bin/cargo" "$@"
}
```

`newrun.sh` makes `$EVID/runs/<UTC stamp>-<pid>` with a plain `mkdir`, which fails if the folder exists, and prints its path. The session runs `RUN=$(/bin/sh …/newrun.sh)`, then `RUN="$RUN" /bin/sh …/<step>.sh`. Each step begins with `: "${RUN:?}"`.

### 2.5 Setup steps (the session; network; writes outside the repo)

1. **Preflight.** At S0, before C1 exists, the session runs these lines from a copy in the run folder. C1 then puts the same lines in `preflight.sh` for the guide.
   - Disk and power: `df -k /`, and `pmset -g batt` (the Mac must be on the charger). Long steps run under `caffeinate -dims /bin/sh <step>`.
   - Processes, counted by name only: `pgrep -x <name> | wc -l` for cargo, rustc, java, adb and Godot, and `pgrep '^qemu-system' | wc -l`. There is no `-f` and no `-l`, so no process's arguments are read or printed. A refusal in Codex's sandbox is recorded as "unknown".
   - Ports: `nc -z -G 2 127.0.0.1 <port>`. Port 5037 is recorded only as in use or not; the shared adb server is never touched. Ports 5137, 5640 and 5641 must be free. If one is taken, use the next free set (5139, and 5642/5643) and record it.
   - The SDK: each package's `Pkg.Revision` from its `source.properties` must match 2.1. The NDK's file puts spaces around `=`, so the pattern allows them. Record the names in `licenses/`.
   - The emulator: `file "$SDK/emulator/qemu/darwin-aarch64/qemu-system-aarch64"` must say arm64, and `"$EMU_BIN" -accel-check` must report Hypervisor.Framework as usable.
   - `ls -A ~/.android`, names only, saved as the "before" list.
2. **JDK** (`setup.sh`). Download it, check the SHA-256, and unpack it into `$T`. List the tarball, then delete it. Record `java -version`.
3. **Templates.** Download the `.tpz` and `SHA512-SUMS.txt`, and check with `shasum -a 512 -c`. Unzip only `android_debug.apk`, `android_release.apk` and `version.txt` into the templates folder of 2.1. `version.txt` must read `4.7.2.stable`. Delete the `.tpz`.
4. **Rust.** Run `RUSTUP_HOME="$T/rustup" ~/.cargo/bin/rustup toolchain install 1.98.1 --profile minimal --target aarch64-linux-android --no-self-update`. Record `"$TC/bin/rustc" -V` and the nix shell's `rustc -V`.
5. **Crates.** In `driving-simulator/`, run `rcargo fetch --locked`, so that C1 can build `--offline`. The lock file has no `cc`, `bindgen` or `clang-sys` (answer, verified[8]).
6. **AVD.**
   - Run `printf 'no\n' | env HOME="$AHOME" "$SDK/cmdline-tools/latest/bin/avdmanager" create avd -n "$AVD" -k "system-images;android-34;google_apis;arm64-v8a" -d pixel_7`. The `no` answers its question about a custom hardware profile. Use `medium_phone` if `pixel_7` is not listed.
   - Then check:
     - `ls -A "$ANDROID_AVD_HOME"` shows `ds-api34-arm64.avd` and `.ini`;
     - the `ls -A ~/.android` names equal the "before" list.

   If they don't, stop and report. The re-try passes `-p "$ANDROID_AVD_HOME/$AVD.avd"`.
7. **Pages.** `track docs new` for the two pages of section 9.
8. **Disk** (`disk.sh <label>`, at D1 after setup, D2 after C1 and D3 after the device runs).
   - It measures `du -sk` of each new folder: the JDK, `$T/rustup`, `$AHOME`, `$GH`, `$SIM/target/rustup` and `$EVID`.
   - It also measures the reused `$SDK` and `$T/godot-4.7.2`, plus `df -k /`.
   - `-partition-size 6144` sets only the data partition's size ("system data partition size in MBs", emulator command-line page). So the AVD's whole folder is what gets reported, at D3.

## 3. The build

### 3.1 Code changes

The changes are in the game's folder, `driving-simulator/.gitignore` and the tools folder. No Rust file, manifest or lock file changes.

**(a) New `game/data_folder.gd`** (and its `.uid`):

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

Why the seam is needed:
- In an Android template the resource dir is chopped to `""`, so `globalize_path("res://../data/x")` gives a relative path that neither Godot's file access nor the bridge's `std::fs` (`crates/godot-bridge/src/lib.rs:205-233`) can open.
- `user://` is the app's files folder, an absolute path (`os_android.cpp:741-752`, `GodotIO.java:162-164`), with `/data/user/0` resolved to the real folder (`os_android.cpp:68-83`).

A check's fixture such as `res://tests/district_route_quiet.toml` maps the same way. That fixture names no other file (`game/tests/district_route_quiet.toml:6-12`).

**(b) 14 call sites** change from `ProjectSettings.globalize_path(` to `DataFolder.path(`, keeping the same argument:
- `main.gd:82`, `:84`, `:232` (two calls), `:236`, `:875`, `:913`, `:1014`
- `modes.gd:13`, `:15`
- `texts.gd:26`, `:28`
- `settings.gd:159`
- `controls.gd:279`

Left alone:
- `main.gd:475`, `:480` and `settings.gd:53`. These are `user://`, the player's own data.
- `main.gd:1179`, the picture run, which is Mac-only.

Each of the five scripts preloads the helper as `DataFolder`, as the checks preload `LocalHome` (`tests/paths.gd:10`). The review counted 20 calls in these files: plan 1's 16, smoke's two among them, and the four left alone (verified[14]).

**(c) `tests/smoke.gd`.** The fixed `REPLAY_FILE` (`:12-13`) and its two path calls (`:65-66`) give way to a folder of the check's own, `DirAccess.create_temp("smoke-check")`. The replay is `smoke.replay` inside it. This is exactly how `tests/instruments.gd:67-72` does it, and Godot removes the folder when the check ends.
- On the Mac, two smoke runs no longer share a file (`checks.md:53-54`).
- On Android the folder is the app's cache (`os_android.cpp:771-782`, `GodotIO.java:150-160`).
- The assertions (`:49-81`) and the output lines (`:84-87`) are unchanged.

**(d) `game/local_home.gd`.** The computer branch keeps its lines (`:15-17`, `:21-22`).

```gdscript
const DataFolder := preload("res://data_folder.gd")
## The checks exported for Android, by their presets' custom features (game/export_presets.cfg): only these accept
## the app's own folders.
const ANDROID_CHECKS: Array[String] = ["android_paths", "android_smoke", "android_district", "android_drawing"]
## A file every start reads, which must have been copied into the app's folder.
const STAGED := "res://../data/modes/modes.csv"
## An Android app's private storage: /data/data/<app> or /data/user/<n>/<app>.
const APP_ROOT := "^/data/(data|user/[0-9]+)/[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*)+$"

static func inside() -> bool:
	if OS.has_feature("android"):
		return ANDROID_CHECKS.any(func(f: String) -> bool: return OS.has_feature(f)) and app_private(folders()) \
				and FileAccess.file_exists(DataFolder.path(STAGED))
	# unchanged: every folder begins with the project's local/ folder

## Whether four folders, in the order folders() gives them, all lie in one Android app's private storage (the parent
## of the user-data folder), never in shared storage.
static func app_private(dirs: Array[String]) -> bool:
	if dirs.size() != 4:
		return false
	var root := dirs[3].get_base_dir()
	if RegEx.create_from_string(APP_ROOT).search(root) == null:
		return false
	return dirs.all(func(folder: String) -> bool: return folder.begins_with(root + "/"))
```

- On Android, `outside()` says which condition failed: not an exported check, folders not the app's own, or files not staged. It names `DataFolder.path("res://../")`.
- On Android, Godot's four folders are:
  - the config, which is the user-data folder plus `/config` (`os_android.cpp:857-859`);
  - the data, which is the user-data folder (`:501-503`);
  - the cache (`:758-769`);
  - the user data (`:741-752`).

  All four lie under `/data/data/<app>/`.
- The header comment (`:1-5`) gains one sentence.
- The game never calls `LocalHome`.

**(e) `tests/paths.gd`.** After its verdict, it calls `LocalHome.app_private` on four made-up lists:
- one app's own storage, which is accepted;
- shared storage (`/storage/emulated/0/Android/data/<app>/…`), which is refused;
- a list with one folder in `/data/local/tmp`, which is refused;
- a computer's folders, which are refused.

`PATHS OK` needs both the real verdict and the four cases. Its refusal when started without `run.sh` (`:1-5`, `:13-16`) is unchanged. The literals avoid `/Users/`, which the scan flags.

**(f) `game/project.godot`.** Four lines under `[application]`, after `:10`:

```
run/main_scene.android_paths="res://tests/paths.tscn"
run/main_scene.android_smoke="res://tests/smoke.tscn"
run/main_scene.android_district="res://tests/district.tscn"
run/main_scene.android_drawing="res://tests/drawing.tscn"
```

It also gets `textures/vram_compression/import_etc2_astc=true` under `[rendering]` (`:22-25`), without which the export is refused (`export_plugin.cpp:3148-3153`).

The official templates take no scene on the command line:
- `SConstruct:272-278`, `:1101-1102`;
- godot-build-scripts `build-android/build.sh:10`, `:92-95`;
- `main.cpp:4090-4111`, `:1768-1786`;
- `GodotActivity.kt:96-121`.

A preset's custom feature selects the override (`feature_tags.rst:153-186`; `main.cpp:4336` reads the scene with `GLOBAL_GET`, `project_settings.h:265`). The review confirmed these (verified[17]).

**(g) `game/driving_simulator.gdextension`.** One line: `android.debug.arm64 = "res://../target/rustup/aarch64-linux-android/debug/libgodot_bridge.so"`.
- On the device, the library is opened by file name (`os_android.cpp:220-228`).
- The export stores it at `lib/arm64-v8a/` (`export_plugin.cpp:799-831`).

**(h) New `game/export_presets.cfg`, tracked.** Six presets:

| Preset | `custom_features` | `command_line/extra_args` |
|---|---|---|
| `Android` (the game, `runnable=true`) | — | — |
| `Android paths` | `android_paths` | — |
| `Android smoke` | `android_smoke` | — |
| `Android district` | `android_district` | — |
| `Android drawing` | `android_drawing` | — (cap 30, `drawing.gd:26`) |
| `Android drawing 120` | `android_drawing` | `-- --fps=120` (`drawing.gd:27-29`) |

Every preset has:
- `gradle_build/use_gradle_build=false`;
- `architectures/arm64-v8a=true` only;
- `package/unique_name="com.example.drivingsimulator"`;
- `package/signed=true`;
- `export_filter="all_resources"`.

There is no `export_path` and no keystore line. Godot keeps its secret options in `.godot/export_credentials.cfg` (`.gitignore:13`). If Godot rewrites the file, the committed form is Godot's, after the scan.

**(i) `driving-simulator/.gitignore`.** Under `:10-14`, add `*.apk`, `*.aab`, `*.keystore` and `*.jks`.

**(j) Tools in `project/reviews/T-2326/android/`**, on the precedent of `project/reviews/T-2151/baseline/baseline.py`:
- `env.sh`, `newrun.sh`, `setup.sh`, `preflight.sh`, `disk.sh`;
- `build.sh`, `export.sh`, `scan.py`;
- `mkinputs.py`, `drives.sh`, `stagecheck.sh`, `device.sh`;
- `compare.py`, `test_compare.py`.

Each file's first lines say what it is.

### 3.2 Cross-compiling (`build.sh`; Codex; no nix, no network)

```sh
cd "$SIM"
rcargo build --locked --offline --target aarch64-linux-android -p godot-bridge                 > "$RUN/build/bridge-android.log" 2>&1
rcargo build --locked --offline --target aarch64-linux-android -p sim-server --bin sim-headless > "$RUN/build/headless-android.log" 2>&1
rcargo build --locked --offline --target aarch64-apple-darwin  -p sim-server --bin sim-headless > "$RUN/build/headless-mac.log" 2>&1
```

Scope:
- `CARGO_TARGET_DIR`, the linker and the page-size flags exist only inside `rcargo`.
- Nix's `target/debug` and every other cargo command never see them.
- `aarch64-linux-android29-clang` matches Godot's Vulkan minimum of SDK 29.
- Both alignment flags follow the Android page-size guide for older NDKs.
- The repository's `.cargo/config.toml` sets only `RUST_MIN_STACK` for the processes cargo starts (`:9-10`). It sets no linker, flags or wrapper, and `driving-simulator/` has no `.cargo/` folder of its own. The flake exports `RUSTC_WRAPPER` from its shell hook, not from a config file (`flake.nix:64-70`), and `rcargo` removes it.

Checks, saved in `build/`:
- **Sources unchanged during the build.** A SHA-256 over every file under `crates/`, plus `Cargo.toml` and `Cargo.lock`, is taken before and after. They must be equal.
- **ELF.** Running `"$LLVM/llvm-readelf" -lW` on `libgodot_bridge.so` and on the Android `sim-headless` must show every LOAD at Align 0x4000. `-d` gives the NEEDED list. `"$LLVM/llvm-nm" -D --defined-only` must hold `gdext_rust_init` (`.gdextension:6`).
- **Build ids**, matched with the crate's version:

  ```sh
  VER=$(sed -n 's/^version = "\([0-9][0-9.]*\)"$/\1/p' "$SIM/crates/sim-core/Cargo.toml" | head -n 1)
  RE="sim-core/$(printf '%s' "$VER" | sed 's/[.]/[.]/g')[+][0-9a-f]{16}"
  ids() { LC_ALL=C grep -aoE "$RE" "$1" | sort -u; }
  ```

  - The three rustup files (the Android bridge, the Android `sim-headless` and the Mac `sim-headless`) must each hold exactly one id, and it must be the same id.
  - Nix's `target/debug/sim-headless` holds another id, which is recorded. The review found `sim-core/0.1.0+9d24c245f2814664` in it (verified[11]).
  - No hash is compared until the two rustup ids match.

### 3.3 The Mac-side prerequisites (the session, nix, at S0)

- `./run.sh --headless --quit-after 1`. It builds nix's `target/debug/libgodot_bridge.dylib` (the editor loads it during the export), writes `local/worlds/district.network` (mirrored and staged later) and imports the project (`run.sh:20-31`, `:44`).
- `nix develop .. --command cargo build --manifest-path Cargo.toml --bin sim-headless` builds R0's binary.

### 3.4 Export and the credential scan (`export.sh`; Codex with `--add-dir $EVID` and `$GH`; the session if refused)

- `env HOME="$GH" "$G" --headless --path "$SIM/game" --import`.
- Then a here-document of `slug|preset` lines is read with `IFS='|' read -r slug preset`. For each line it runs `env HOME="$GH" "$G" --headless --path "$SIM/game" --log-file "$RUN/export/$slug.log" --export-debug "$preset" "$RUN/export/apk/$slug.apk"`.
- No other Godot may run during the import and the export (`pgrep -x Godot | wc -l` must be 0), since `game/.godot/` is shared with the Mac checks.
- **Editor settings.**
  - A fresh `$GH` takes its Java path from `JAVA_HOME` and its SDK path from `ANDROID_HOME`.
  - The step checks with `grep -c` that both keys are non-empty, and prints no value.
  - No step reads `debug_keystore_pass`.
- **Debug keystore.**
  - Godot makes it with keytool (`export_plugin.cpp:927-984`, `:4500`) at `$GH/…/keystores/debug.keystore`, with Godot's public debug default (`export_plugin.h:54-55`).
  - Only its existence and size are checked.
  - The guide names only `GODOT_ANDROID_KEYSTORE_DEBUG_PATH`, `_USER` and `_PASSWORD` (`export_plugin.h:47-49`).
- **APK checks**, saved in `export/`:
  - `$BT/zipalign -c -P 16 -v 4`;
  - `$BT/aapt2 dump badging`;
  - `aapt2 dump xmltree --file AndroidManifest.xml`, which must show `debuggable`;
  - `apksigner verify --print-certs`;
  - SHA-256 and size;
  - `unzip -l`;
  - the `.so` files unpacked into the run folder and read with `llvm-readelf -lW`.

  These are static 16 KB checks only, not a 16 KB runtime test.
- **The scan** (`scan.py`), silent by design.
  - Targets: the tracked candidates (`export_presets.cfg`, `project.godot`, the `.gdextension`, every changed game script, the tools and the pages), plus every APK, with each entry decompressed.
  - Pattern ids:
    - a keystore option with a value (`keystore/…="x"`);
    - a keystore editor setting with a value;
    - `GODOT_ANDROID_KEYSTORE_*` with a value;
    - a private-key block;
    - `-storepass` or `-keypass` with a value;
    - a key file entry (`*.keystore`, `*.jks`, `*.p12`, `*.pem`, `export_credentials.cfg`, `editor_settings*`);
    - in tracked files only, a home path `/Users/<name>/`, which is an environment detail.
  - Output: only `SCAN OK <label> (<n> files)`, `SCAN FAIL <label>: <file>:<line or entry> <pattern id> (text withheld)` and `SCAN ERROR <label>: <file>: <reason>`.
  - Exit codes: 0 when clean, 1 on any match, 2 on a scanner error (unreadable file, bad zip, missing target or no target).
  - The matched text is never printed or written.
  - Home paths inside the APK's debug `.so` are counted as information only, since the APK is never committed or shared.

### 3.5 The emulator, isolated (`device.sh`; the session; needs a window)

**Three functions.** No other form of adb appears in the scripts:

```sh
adbp() { env HOME="$AHOME" ADB_LOCAL_TRANSPORT_MAX_PORT=5554 ANDROID_ADB_LOG_PATH="$RUN/device/adb-server.log" "$ADB_BIN" -P "$ADB_PORT" "$@"; }
dev()  { adbp -s "$SERIAL" "$@"; }
prop() { dev shell getprop "$1" | tr -d '\r'; }      # getprop takes one name: one call per property
```

Every call carries the server's environment, so a server that adb starts again by itself is isolated in the same way.

**Our own adb server**, started with `adbp start-server`.
- adb keeps its keys in `$HOME/.android` and does not read `ANDROID_USER_HOME` (AOSP `adb_utils.cpp`, android14-release, `:275-321`; the same on main). So `HOME` is what isolates the keys.
- A maximum below 5555 turns off its emulator scan (`client/transport_emulator.cpp`, main, `:54-66`, `:166-172`), so it never connects to anyone else's emulator.
- Preflight found 5137 free, so this server is ours.
- Then:
  - `ls -A "$AHOME/.android"` must show `adbkey` and `adbkey.pub` (names and modes only; `adbkey` must be `-rw-------`);
  - the names in `ls -A ~/.android` must still equal the preflight list;
  - whether `~/.emulator_console_auth_token` exists is recorded at preflight and after the run (existence only, never its content), and a new one is reported.

**The emulator.** Started after our server:

```sh
env HOME="$AHOME" ANDROID_ADB_SERVER_PORT="$ADB_PORT" "$EMU_BIN" -avd "$AVD" -port "$EMU_PORT" -gpu host \
  -no-snapshot -no-boot-anim -no-audio -memory 4096 -cores 4 -partition-size 6144 > "$RUN/device/emulator.log" 2>&1 &
EMU_PID=$!
```

- Console 5640 and adb 5641 lie within 5554-5682 (emulator command-line page).
- They are outside every default adb server's scan of 5555-5586, and away from 5601, which adb leaves to Wear (`transport_emulator.cpp:47-52`).
- The emulator reads `ANDROID_ADB_SERVER_PORT` to choose the server it registers with (`AdbHostServer_unittest.cpp`, emu-master-dev, `:55-74`). adb connects a registering emulator (`adb.cpp`, main, `:1522-1533`), and that path checks no port range, only that the emulator is not already connected (`transport_emulator.cpp:75-77`, `:135-150`).
- `EMU_PID` and its children (`pgrep -P "$EMU_PID"`, PIDs only) are recorded as ours. `ps -o pid=,comm= -p <pid>` is run on our own PIDs only.

**Serial and a bounded boot.**
- `SERIAL=emulator-5640`.
- Every 2 s, up to a 300 s deadline (`date +%s`), the script checks three things:
  - `adbp devices` lists the serial as `device`;
  - `prop sys.boot_completed` is 1;
  - `kill -0 "$EMU_PID"` succeeds.
- If our server never lists the serial, the script runs `adbp connect 127.0.0.1:5641`, takes that serial, and records it.
- On a timeout or an exit, the log is kept, our processes are stopped (below), and the run ends.

**Identity, before any install.** Each must hold:
- `dev emu avd name | head -n 1 | tr -d '\r'` is `ds-api34-arm64`. If the console command fails, and always on the TCP serial, `prop ro.boot.qemu.avd_name` must give it.
- `prop ro.build.version.sdk` is `34`.
- `prop ro.product.cpu.abi` is `arm64-v8a`.
- `prop ro.boot.qemu` or `prop ro.kernel.qemu` is `1`.
- `dev get-state` is `device`, not `unauthorized`.

Also recorded:
- `ro.build.fingerprint`, `ro.hardware.vulkan` and `ro.hardware.egl`, one `getprop` each;
- `getconf PAGE_SIZE`;
- `wm size`;
- `wm density`.

No `adb root`.

**The run's folder on the device.** `DEV=/data/local/tmp/ds-<run id>`, made with `dev shell mkdir "$DEV"`. There is no `-p`, so an existing folder stops the run.

**The app and its data.**
- `dev uninstall "$PKG"` runs once at the start of each run. It acts only on our AVD; "not installed" is fine and is recorded.
- The paths APK goes in first.
- Then the files are staged from the immutable inputs (4.2):

  ```sh
  env COPYFILE_DISABLE=1 tar --no-mac-metadata --no-xattrs --format ustar --exclude '*@*' -C "$INPUTS/project" -cf - data local game \
    | dev exec-in "run-as $PKG sh -c 'mkdir -p files/project && tar -xf - -C files/project'"
  ```

  The device command is one quoted string, so the device's shell parses it whole.

**Verified before every launch.**
- The pushed `stagecheck.sh` runs `run-as "$1" sh -c 'cd files/project && find . -type f -exec sha256sum {} +'` on the device.
- Its output is sorted on the Mac (`LC_ALL=C sort -k2`) and must equal the inputs' `stage.sha256`.
- Any missing, changed or extra file stops the launch. This also catches a failed `tar` in the pipe.
- `run-as $PKG ls -A files` is recorded each time. It may show only `project` and Godot's own files, so a replaced APK keeps only this experiment's data.

**Launch.**
- The component from `cmd package resolve-activity --brief $PKG` (last line) must be `com.example.drivingsimulator/com.godot.game.GodotAppLauncher`.
- `dev logcat -c`, then `dev shell am start -W -n <component>`.
- `dev logcat -d -s godot` is polled every 2 s for the scene's line, up to the scene's deadline (4.1).
- `dev logcat -d -v threadtime` is saved to the run folder.
- `dev shell am force-stop $PKG`.

**Stop.** A trap on EXIT, INT and TERM:
1. `dev emu kill`, which reaches our serial only.
2. Wait up to 60 s for our recorded PIDs to exit.
3. Then send TERM, and after 10 s KILL, to those PIDs only.
4. `adbp kill-server`, which stops our server on 5137 and never 5037.

Nothing is deleted on the device.

## 4. The checks

### 4.1 The scenes on the emulator (A1)

Each scene is preceded by the stage check, and each one's logcat is saved.

| Order | APK | Success line | Deadline | What it proves |
|---|---|---|---|---|
| 1 | paths | `PATHS OK` with the four Android folders and the rule's cases | 60 s | `LocalHome`'s positive Android case. It also records where Godot keeps its folders on Android. |
| 2 | smoke | `SMOKE OK` | 180 s | The input path end to end, a replay saved and played in its own temp folder, and the take-over (`smoke.gd:22-87`). |
| 3 | district | `DISTRICT OK` | 300 s | See below the table. |
| 4 | drawing | `DRAWING OK` | 120 s | 4.3, cap 30. |
| 5 | drawing 120 | `DRAWING OK` | 120 s | 4.3, cap 120. |
| 6 | game | no result line | 20 s | After 20 s, `dev exec-out screencap -p > device/menu.png`, with the PNG signature checked. The log must hold none of "The simulation library did not load" (`main.gd:198-201`), "Can't open dynamic library", "FATAL EXCEPTION" or "Fatal signal". |

The district check proves the parts the review found missing:
- The menu's traffic flags come through `exercise_has_traffic` (`main.gd:875`).
- The district's free drive has vehicles near the car within 10 s (`district.gd:30`, `:66`). That loads the world, the profile (`main.gd:232-240`) and the exercise's traffic file (`data/exercises/district.toml:16`) through the new path.
- The quiet route is the check's own copy under `res://tests/` (`district.gd:27`, `:85`).
- The lights, and the red light's row opening its replay (`district.gd:1-19`).

Scenes run before any drive set, so the Mac is otherwise idle.

- A `FAIL` line, or no line by the deadline, is a failure. Its log is kept, and section 5 applies.
- Evidence:
  - `export/*.log`;
  - `device/install-<slug>.log`;
  - `device/<slug>.logcat`;
  - `device/<slug>.line`;
  - `device/identity.txt`;
  - `device/staged-<slug>.sha256`;
  - `device/menu.png`;
  - `blockers.md`.

### 4.2 The recorded drives and their fingerprints (A2)

**What is compared.**
- The last line, `# final_tick=N state_hash=<16 hex>`, is the hash of the whole state. That includes the snapshot header with the build id (`sim-headless.rs:172-176`; `snapshot.rs:25-30`; `lib.rs:581-584`).
- A row is a rounded part of the state (`sim-headless.rs:120`, `:142`). Rows start at tick 1, and the last row's tick equals `final_tick` (`project/reviews/T-2151/baseline/district-kerb.sample.csv:2`, `:17`, `:20`).
- The review changed the horn for one tick in memory. The hash differed at tick 1 and matched again at tick 2, while every row and every 60th hash matched (verified[25]).
- So rows and samples do not prove per-tick equality, and a divergence can heal.

**Immutable inputs** (`mkinputs.py`, C1), in `$EVID/inputs/<id>/`:
- `project/`: copies of `data/`, `local/worlds/`, `crates/sim-core/tests/vehicles/` and `game/tests/*.toml`.
  - Scenario paths are relative to the file (`scenario.rs:26`, `:30`, `:35`).
  - Some start under `starts/` (`district-contact.toml:8`).
- Cuts in `project/data/scenarios/`, named `<drive>@<t>.toml`. Each is its original with only the `ticks =` line changed.
  - `mkinputs.py` stops unless there is exactly one such line, and unless no source name holds `@`.
  - Cuts work because `parse` sets no bound on input ticks (`scenario.rs:94-117`), and `sim-headless` runs exactly `inputs()` (`scenario.rs:174`; `sim-headless.rs:122`).
  - The review ran three cuts in memory, among them traffic, manual gearing and a reset, and their rows matched their originals' (verified[23]).
- Lists:
  - `P.list`: the 38 originals, with `--check`. Cuts run without it, since a cut ends before its expected faults and finish.
  - `S.list`: every multiple of 60 below each drive's ticks. That is 1,420 cuts and 5,395,920 ticks.
  - `K.list`: `district-contact` at every tick from 1 to 4,334. That is 4,334 cuts and 9,393,945 ticks. Its tick 4,335 is P's final line.
  - `T.list`: `district-contact@1` ten times, to time a start.
- Manifests:
  - `manifest.sha256`: every file, as `shasum -a 256` lines sorted by path;
  - `stage.sha256`: the subset staged into the app;
  - `expected.tsv`: set, name, file, tick and drive.
- `<id>` is the first 16 hex of the SHA-256 of `manifest.sha256`. Once everything is written, `chmod -R a-w`.

The counts are 38 drives and 86,725 ticks, recounted in this session and by the review (verified[21]); the cut counts are the review's corrected ones (verified[24]).

**Per-run outputs** (`drives.sh <binary> <inputs project> <list> <new output folder>`):
- It is POSIX `sh`, for macOS `sh` and Android's shell. It runs from the inputs folder with `--worlds local/worlds` (`sim-headless.rs:8-13`, `:33`).
- It creates the output folder with a plain `mkdir`, which fails if the folder exists.
- It writes `RUN` first: the run id, the inputs id, and the binary's SHA-256, computed by the runner itself.
- Each original gets `<name>.out`, `<name>.err` and `<name>.rc`, and its start and end seconds go to `times.tsv`.
- Each cut adds one line to `cuts.tsv`:
  - name;
  - exit code;
  - number of lines that are not comments;
  - last row;
  - the `# finished_at` line;
  - the final line.

  A cut's stderr is kept only when it is not empty.
- `DONE` comes last.

**The three binaries:**

| Run | Binary | Where | Sets |
|---|---|---|---|
| R0 | nix `target/debug/sim-headless` | Mac | P: before C1 from the repository folder, and after, both from the repository and from the inputs |
| R1 | `target/rustup/aarch64-apple-darwin/debug/sim-headless` | Mac | P, T, S, K |
| A1 | `target/rustup/aarch64-linux-android/debug/sim-headless` | emulator, `$DEV` | P, T, S, K |

**A1 on the device.**
- Push:
  - `dev push "$INPUTS/project" "$DEV/"`;
  - the lists, `drives.sh` and `stagecheck.sh`;
  - the binary explicitly, `dev push "$SIM/target/rustup/aarch64-linux-android/debug/sim-headless" "$DEV/sim-headless"`, then `chmod 755`.
- Verify on the device:
  - `sha256sum "$DEV/sim-headless"` equals the Mac file's.
  - `find` plus `sha256sum` over `$DEV/project`, sorted on the Mac, equals `manifest.sha256`.
  - The binary with no arguments exits 2 and prints its usage (`sim-headless.rs:25-31`), which proves it runs.
- `dev shell mkdir "$DEV/out"` once. Each set then runs detached: one quoted remote string, `cd $DEV && nohup sh $DEV/drives.sh … > $DEV/out/<set>.log 2>&1 &`.
- The script polls `dev shell test -f $DEV/out/<set>/DONE` until twice the projection plus 10 minutes, then runs `dev pull`.

**Cost, measured then projected.**
- P and T run first, on each side.
- A cut at `t` costs about `t/T` of its original plus one start.
- If K projects above 2 hours on either side, the per-tick drive becomes `district-red-light` (2,800 ticks, 3,918,600 cut ticks; `district-red-light.toml:12-14`). The report then says traffic is covered by rows and samples only.
- Only `district-contact` and `district-route-traffic-clean` run with traffic. The other 36 have `traffic = "none"`.
- If S projects above 2 hours, the two route drives (16,130 and 17,080 ticks) are sampled every 600 ticks, and the report names them.
- A debug build runs "tens of microseconds a tick" when replaying (`replay.rs:298`). Traffic costs more.

**Validity**, checked by `compare.py` on each side and set before anything is compared. Any failure exits 2, which means inconclusive: rerun.
- `DONE` is present.
- `RUN`'s inputs id is the inputs' id, and its binary hash is the expected file's.
- The two sides' build ids (3.2) are equal.
- Exactly the expected names are there: none missing, none twice, none extra. An extra name means a stale or foreign file.
- Every exit code is 0. A `--check` failure or any error on either side makes the set invalid, and **equal non-zero codes are never a match**.
- Every original has:
  - the header (`sim-headless.rs:120`);
  - exactly `ticks` rows;
  - its fault and finished lines;
  - last, one line matching `^# final_tick=([0-9]+) state_hash=([0-9a-f]{16})$`, with `final_tick` equal to its own last row's tick.
- Every cut at `t` has:
  - `t` rows;
  - a last row equal to row `t` of the same side's original;
  - a well-formed final line, with `final_tick` equal to that row's tick.

**Comparisons.** `compare.py` exits 0 when the sides are equal and 1 when they are valid but different.
- **A1 against R1, for every drive:**
  - every row, fault, finished and final line;
  - every sample tick's hash.

  For `district-contact`, the per-tick list (K plus P's final) is compared in order at every tick.
- **How each drive is reported.** One of these:
  - "equal at every row, at every 60th tick and at the end";
  - "final-only mismatch", when every sample is equal and the final is not, which is searched for explicitly;
  - "differs at samples [list]", with the first differing row's tick.

  For `district-contact`, the report gives the first differing tick and every differing tick. No drive is called equal at a tick that was not compared.
- **The exact first divergence of any other differing drive (L).**
  - `mkinputs.py` makes a new immutable set: cuts at every tick from 1 up to the first differing sample, or to the last tick for a final-only mismatch.
  - It skips ticks already run, and stays within 20,000,000 cut ticks a side, which reaches tick 6,324.
  - Both sides run it, and `compare.py` names the first differing tick.
  - The search starts at tick 1, never 59 ticks before a sample, and never assumes a divergence persists.
  - If the budget ends first, the report says "equal at every tick up to X; the first difference lies after X and at or before s". Any further run waits for the coordinator's go.
- **R1 against R0.** Every line must be equal except the final hash, which moves with the build id (`docs/driving-simulator/modules.md:108-109`). A different row is a finding about the two compilers. It is written down, not fixed.
- **R0 before against R0 after,** both from the repository: byte-identical.
- **Within one side.** The cuts that S and K share (`district-contact` at multiples of 60) must give the same hash twice.
- **Sanity.** One original run from the repository folder and from the inputs must give the same output.

**`test_compare.py`** (C1). Each case is a synthetic pair of folders in a temporary directory, with its expected exit code:

| # | Case | Expected exit | Expected report |
|---|---|---|---|
| 1 | identical sides | 0 | — |
| 2 | a missing cut | 2 | — |
| 3 | a cut listed twice in `cuts.tsv` | 2 | — |
| 4 | a stale extra file | 2 | — |
| 4 | a `RUN` with another inputs id | 2 | — |
| 5 | a final line with 15 hex digits | 2 | — |
| 5 | a final line in upper case | 2 | — |
| 5 | a final line with trailing text | 2 | — |
| 5 | no final line | 2 | — |
| 6 | both sides exit 1 on the same drive | 2 | never "equal" |
| 7 | the per-tick list differs only at tick 75; ticks 60, 120 and the end agree | 1 | first divergence 75 |
| 8 | per-tick data differ at tick 10 and from 590 on; first differing sample 600 | 1 | first divergence 10, not 541 |
| 9 | every sample equal, final different | 1 | "final-only" |
| 10 | a sample differs at 120 and agrees at 180 and at the end | 1 | lists 120 |
| 11 | rows differ while every hash agrees | 1 | — |
| 12 | a cut whose last row is not row `t` of its original | 2 | — |

**Evidence:**
- `drives/{R0-before,R0,R1,A1}/{P,T,S,K,L}/`;
- the two fingerprint lists, `drives/R1-K.hashes` and `drives/A1-K.hashes` (tick and hash, in order);
- `drives/compare.txt`;
- `drives/cost.txt`.

**What it proves, and what it does not.**
- The emulator runs arm64 code on the Mac's own CPU. What differs is the operating system, the C library and the compiler target.
- Rapier runs with `enhanced-determinism`, and sim-core uses `libm` (`driving-simulator/Cargo.toml:28-29`, `:36-38`).
- Phone CPUs are left for T-2113's experiment 5 (`project/tasks/T-2113.md:64`; report `:386`).

### 4.3 Frame times, not phone numbers (A3)

**What is timed.**
- After a warm-up of `max(30, cap)` frames, the drawing check times 90 frames and prints `DRAWING OK <f> frames per second, …` (`drawing.gd:9`, `:55-68`).
- The mean ms per frame is `1000 / f`, which is 1000 × the elapsed seconds / 90.
- Godot's `--print-fps` lines are not used. The scene can end before Godot prints one (verified[27]).

**The caps** are the two that `checks.md:83` documents: 30, the default (`drawing.gd:26`), and 120, `-- --fps=120` (`drawing.gd:27-29`).
- On the emulator they are the two drawing presets.
- On the Mac they are the documented headless runs (4.4).
- The emulator's display may hold either cap to its refresh rate, so each figure is reported as measured, never as the cap.

**Each figure carries** (rule 12, `docs/driving-simulator/system-model.md:179-183`):
- the exact command: the preset and its arguments plus the `am start` line, or on the Mac the `run.sh` line;
- the machine: Apple M4 Pro, 24 GiB, macOS 26.5.2, on the charger, with no host name;
- the date and time in UTC;
- the renderer, from Godot's start-up line in the log (driver, method, device);
- the cap;
- the actual GPU mode: the emulator's `-gpu host` flag, its log line naming the graphics backend, and `ro.hardware.vulkan` and `ro.hardware.egl`, one `getprop` each.

The Mac's headless runs draw nothing, so they are pacing figures and are labelled so.

**If drawing is blocked** (no OK line), A3's frame-time part is reported unmeasured, with its log, and the box stays unticked.

### 4.4 The Mac stays the same (the session, through `run.sh`)

Run before C1, at S0, and again after everything else in S3, with the emulator stopped.

**Before and after, each in its own run folder** (`checks.md:40-75`):
- the 21 checks without a screen (`checks.md:80-102`), with `row_gone` through its two commands (`:104-109`) and `drawing` at both caps, 30 and `-- --fps=120` (`:83`);
- the picture procedure (`checks.md:127-165`):
  - `picture_output` at 1280x720 and at 960x540, each in a fresh folder, with `SCREENSHOTS OK` and `PICTURE OUTPUT OK` giving the same count;
  - the headless `--case=files` run (`PICTURE FILES OK`, `:158-160`);
  - the two commands that must fail;
- R0 from the repository folder.

**After only:** the refusal with a fresh `HOME` outside `local/`. `env HOME="$RUN/mac-after/refusal-home" "$G" --headless --path "$SIM/game" --log-file "$RUN/mac-after/paths-refusal.log" res://tests/paths.tscn --quit-after 60` must print `PATHS FAIL … started without run.sh` and exit 1. Nothing is written to the real home.

**Compare:**
- Every check's OK line must appear in both runs. Timing figures may differ.
- R0's outputs must be byte-identical.
- `git diff --stat` must touch nothing under `crates/` or `data/`, nor `Cargo.toml`, `Cargo.lock`, `run.sh` or `flake.*`.

**Before C1,** the smoke still writes `local/replays/smoke.replay`. The session starts it only when `pgrep -x Godot | wc -l` is 0, and reruns it once if it fails on its replay.

**Window.** A before-and-after compare needs an empty window. The coordinator keeps other lanes' Rust, data and game edits out from S0 to the end of S3. The tree hash of 3.2 is recorded at S0, C1 and S3.

## 5. Fall-backs

No blocker is worked around silently. Each one goes into `$EVID/blockers.md` and the guide:
- what failed, with its exact message and log;
- what was tried;
- the fall-back.

D-0166's fall-back is another bridge that speaks the same messages (`project/decisions/D-0166.md:35-36`; `development-plan.md:122-123`; report `:187-191`, a C++ bridge).

| Blocker | First responses, inside this task | Fall-back if it holds |
|---|---|---|
| gdext fails to load or start | Read logcat. Check NEEDED, `gdext_rust_init` and LOAD alignment. Try a release build and `-Wl,-soname,libgodot_bridge.so`. No Rust code changes. | D-0166's other bridge, written down and not built. A2 still runs, since it needs no gdext. A3's frame part is reported unmeasured. |
| The export fails | Read the export log's configuration errors (`export_plugin.cpp:3040-3153`). | The Gradle build, only with the plan reviewer's or the coordinator's go. Otherwise it is a blocker. |
| The renderer fails | Godot falls back from Vulkan to OpenGL ES 3 by itself (`main.cpp:2396-2398`). Then try `-gpu swiftshader_indirect` (the emulator page's software mode), then `--rendering-method gl_compatibility --rendering-driver opengl3` in the preset's arguments (`main.cpp:1323-1339`). | Written down as "the emulator's graphics on this Mac". |
| `run-as` refused | Check `debuggable` in the manifest dump. | No `adb root`. Staging stops; the blocker is recorded, and the coordinator is asked. |
| A main-scene override is ignored | Check `_custom_features` in the exported project. | A user argument after `--` (`main.cpp:2069-2070`), read by `main.gd`. That is a game-script change, so it needs the reviewer's go. |
| Smoke fails | Keep the logcat and the FAIL line, then sort the cause (see below the table). | A1 is reported as not met, with the cause. |
| District fails | Its line names the step. A file error points at staging, so recheck it. | Recorded with its log. |
| No registration or no boot in 300 s | Keep the logs, stop our processes, and retry once with `-gpu swiftshader_indirect`. | A blocker. |
| Our ports are taken | Use the next free set (5139, 5642/5643) and record it. Never stop someone else's process. | — |

When smoke fails, sort the cause:
- A `LocalHome` refusal: fix the staging or the rule inside the task, and rerun.
- A library or simulation error: the first row of the table.
- A timing assertion (`smoke.gd:62`, `:74`): rerun once with the Mac idle. If it stays, A1 is reported not met on timing, alongside the other scenes' results. A follow-up task on frame-rate-free bounds is proposed; filing it needs the owner's word.

**The blocker route waives nothing else.**
- A2 runs without the game.
- A3's frame times are measured, or reported unmeasured, and never waived.

## 6. Who builds

**Codex** (gpt-6.3-astra at max, sandboxed):
- It writes the repository and the `--add-dir` folders: `$EVID` and `$GH`, plus `~/.cargo` only if the offline build is refused the package-cache lock.
- It does not write `.git/`, opens no window, has no network, and may be refused process listing.

**The session** (Claude, not sandboxed) does every step that needs:
- the network;
- nix;
- a window;
- the emulator or adb;
- a long run;
- the tracker.

| Step | What | Who |
|---|---|---|
| S0 | Claim. Review-base snapshot of every file C1 changes (copies and SHA-256 into `$EVID/base/`). Preflight (2.5). Ask for the empty window. The prerequisites (3.3). `mac-before` (4.4) with R0-before. | session |
| S1 | `setup.sh`, the AVD, `track docs new` twice, disk D1 | session |
| C1 | The code (3.1). The tools, with `test_compare.py` passing. `build.sh`, then `export.sh` with the scan. `mkinputs.py`. A trial of `drives.sh` and `compare.py` on two drives with R1 (`manual-stall`, `district-kerb`). Disk D2. | Codex. The session reruns any command the sandbox refuses, and logs it. |
| S3 | `device.sh`: identity, the scenes (4.1, 4.3), then the A1 sets. The R1 sets on the Mac, after the scenes. `compare.py`. L if needed. Emulator stopped. `mac-after` (4.4). Disk D3. | session |
| C2 | Pages and the handoff draft from `$EVID` (section 9) | Codex |
| S4 | `links.code` and `links.tests`. `track docs touch`, `track build`, `track check`, docs lint. `track log --kind done`, `status=review`, the external review. | session |

That is two Codex builder runs, plus up to five review rounds. Nobody commits. The owner's single commit follows the same-commit rule (`AGENTS.md:66`).

## 7. Boundaries (D-0098)

**What it touches:**
- The sim-game area (`project/areas.yaml:682-690`):
  - `project.godot`, 5 lines;
  - the `.gdextension`, 1 line;
  - the new `export_presets.cfg`;
  - the new `data_folder.gd` and its `.uid`;
  - 14 call sites in `main.gd`, `modes.gd`, `texts.gd`, `settings.gd` and `controls.gd`;
  - `local_home.gd`, for the Android branch;
  - `tests/smoke.gd`, for the temp folder;
  - `tests/paths.gd`, for the rule's cases.
- `driving-simulator/.gitignore` (4 lines) and `driving-simulator/README.md` (2 lines).
- `project/reviews/T-2326/android/`.
- The docs of section 9.
- The task's area is sim-platforms (`project/areas.yaml:706-720`).

**What it must not change:**
- No Rust file, no `Cargo.toml` and no `Cargo.lock`.
  - The build id covers sim-core and road-network, the workspace manifest and lock file, and `build.rs` (`build.rs:1-7`).
  - sim-server and godot-bridge lie outside the id. They still stay unchanged, because they are the compared binary and the bridge.
- `flake.nix`, `flake.lock` and `run.sh`.
- `data/`, which holds the 38 drives.
- The bridge's API and the messages.
- The Mac checks' verdicts.
- No new `.cargo/config.toml`: the linker and the target folder live in `rcargo`, and the repository's own sets only a stack size (`.cargo/config.toml:9-10`).

**The seam:**
- The messages are unchanged (`D-0166.md:35-36`).
- `DataFolder` is a path rule on the game's side, and `LocalHome` is a guard on the checks' side.
- Godot is still known only to godot-bridge (`system-model.md:80-88`, rule 2).

**Data that would have to migrate:** none.

**Blast radius:**
- On a computer, `DataFolder` returns today's call, and `LocalHome` runs today's lines.
- The smoke check's replay moves from `local/replays/smoke.replay` to a temp folder that is removed when the check ends. An old `smoke.replay` stays, git-ignored.
- On Android, both helpers are new.
- Recordings made by the rustup builds play only in rustup builds (rule 5, `system-model.md:111-129`).

**Replacement:**
- A phone build that packs the data replaces only `DataFolder.path`.
- A platform where gdext fails gets another bridge over the same messages.

## 8. Performance and security

### Performance

- `DataFolder.path` is a few string operations per file opened, when a drive starts or a list loads, never per frame. On a computer it is today's call.
- `LocalHome` runs once per check start.
- Fingerprint runs per side:
  - P, 86,725 ticks;
  - S, 5,395,920 cut ticks in 1,420 runs;
  - K, 9,393,945 cut ticks in 4,334 runs;
  - L, at most 20,000,000.

  P and T are measured first, then the rest is projected, with the limits of 4.2.
- The emulator takes 4 GB of RAM and 4 cores.
  - The scenes run on an otherwise idle Mac.
  - After the scenes, both sides' drive sets may run at once, since their timing is not a result.
  - `mac-after` runs with the emulator stopped.
- Disk is measured at D1-D3. The stop rule guards each heavy step.
- These frame times are not floor numbers (`D-0166.md:15`).

### Security and privacy

**Secrets.** No secret goes into a tracked file, the work log, a message or a scratch file, and none is printed (`AGENTS.md:258-262`).
- `export_presets.cfg` has no keystore lines.
- The debug keystore and the editor settings live in `$GH`.
- The scan never prints matched text.
- No step reads `debug_keystore_pass`.
- The pages carry only variable names.

**Environment details.**
- Paths are written home-relative, as the README writes them.
- There is no host name, and only loopback addresses.
- The scan flags `/Users/<name>/` in tracked files.

**Isolation.**
- Our adb server runs on its own loopback port, with its own home and keys. Only the key files' names and modes are checked.
- The shared server on 5037 is never touched.
- Our emulator sits outside every other server's scan.
- Every command goes to one serial.
- Only our own processes are stopped.
- No other process's arguments are read.
- No `adb root`.

**Artifacts.**
- APKs, logcat and outputs stay in `$EVID`, with the `.gitignore` guards.
- There are no store accounts, and the Google APIs image is signed in to no account.
- The debuggable APK is never shared.
- Downloads are checked against published sums.
- The drives are synthetic, so no personal data is involved.

## 9. Pages and the handoff draft

**Sizes** are measured the tracker's way: the body without its generated blocks and reference paths (`project-tracker/packages/core/src/docshape.ts:844-848`). `track check` reports this as `docs.size`. The limit is 20,000 (`docs/tooling/documentation-rules.md:51`).

The review's figures (verified[29]):
- the game page, 19,622;
- `checks.md`, 16,626;
- the system model, 19,930.

So none is over budget, and plan 1's raw counts were wrong.

**New `docs/driving-simulator/sim-platforms/README.md`** (capability, `track docs new`, `documentation-rules.md:36`):
- Platforms: macOS is current. The Android emulator results link to the guide's measured results and evidence folder.
- Limits:
  - the emulator draws with the Mac's GPU;
  - on Android, adb copies the project's files into the app's folder, so an APK alone carries none of them;
  - 16 KB alignment is checked statically only;
  - API 34 only.
- How the data folder, the check presets and the pair of build ids work.
- Boundaries.
- Known gaps, each ending with its task (`documentation-rules.md:53-54`):
  - no real phone yet, `<!-- T-2113 -->`;
  - an exported game on macOS, `<!-- T-2294 -->`.
- Packing the data for phones has no task, so it is written as a Limit (question 4).

**New `docs/driving-simulator/sim-platforms/android.md`** (guide):
- the tools table, with versions, folders, downloads and the measured disk use;
- reproduction: the scripts of 3.1 (j), in order;
- the results:
  - the per-tick verdict;
  - the coverage verdicts, worded as in 4.2;
  - the scenes;
  - frame times with their rule-12 lines;
- blockers and fall-backs.

**`checks.md`:**
- `:53-54`: smoke uses a private folder, like instruments.
- "Running a check" (`:40`): one sentence saying the paths, smoke, district and drawing checks also run on the Android emulator through their presets, with a link to the guide.
- The paths row (`:85`): the Android rule's cases.

**`drive.md`:**
- "Godot's own folders" (`:214-223`): the exported Android checks accept the app's private storage instead, with the project's files staged there.
- A new short section, "The project's files on disk", with the `DataFolder` contract:
  - **Owns:** `game/data_folder.gd`.
  - **Exposes:** the static `path(p)`.
  - **Permitted inputs:** `res://` paths of project files (`res://../data/…`, `res://../local/worlds/…`, check fixtures under `res://tests/`). Never `user://`.
  - **Depends on:** Godot's `OS` and `ProjectSettings`.
  - **Must never know:** the simulation, the bridge, a scene, the settings or the checks.
  - **How it is replaced:** by a function with the same inputs, such as a phone build's that packs the data.
  - **Enforced by:** the Mac checks, the Android checks, and review.
- Front matter `code:` gains `driving-simulator/game/data_folder.gd`.

**`settings.md:199` and `controls.md:202`:** "Depends on" gains the data folder's `path`.

**`sim-game/README.md`:**
- `:120-124`: Android reads the project's files from the app's folder through `game/data_folder.gd`. A macOS export is T-2294.
- `:251` names `data_folder.gd`.
- Net growth stays at or under 100 characters, checked with `track check`.

**`driving-simulator/README.md`:**
- `:56` becomes: "Rust runs only through the repository's nix shell, except the Android cross-build and its Mac comparison build (`target/rustup/aarch64-apple-darwin/debug/sim-headless`), both made by a separate rustup Rust 1.98.1 outside the shell: see the Android guide."
- A row after `:44`: "Rust for Android | rustc 1.98.1 (rustup), target aarch64-linux-android | outside the nix shell; the Android guide".

**`driving-simulator/docs/architecture.md`:** a platforms line under "The pieces" (`:6-22`).

**Touch:**
- `track docs touch T-2326 tech` for the two new pages, `checks.md`, `drive.md`, `settings.md`, `controls.md` and `sim-game/README.md`.
- Then `track build`, which regenerates the parts list (`docs/driving-simulator/README.md:35-44`).

**Not touched:**
- `system-model.md`: no rule changes. Rule 5 already covers the rustup id, and rule 12 is followed.
- `modules.md`, which does not measure the game's scripts (`:43-45`).
- `PROGRESS.md`.

**Tracker, at S4.** Today `links.code` and `links.tests` are empty (`project/tasks/T-2326.md:17-21`). The external review's diff is scoped by them (`project-tracker/packages/core/src/external.ts:398-424`), so every entry is a path.
- `links.code`:
  - `driving-simulator/game/data_folder.gd` and `data_folder.gd.uid`;
  - `local_home.gd`, `main.gd`, `modes.gd`, `texts.gd`, `settings.gd`, `controls.gd`;
  - `project.godot`, `driving_simulator.gdextension`, `export_presets.cfg`;
  - `driving-simulator/.gitignore`;
  - `project/reviews/T-2326/android`.
- `links.tests`:
  - `driving-simulator/game/tests/smoke.gd`, `paths.gd`, `district.gd`, `drawing.gd`;
  - `project/reviews/T-2326/android/test_compare.py`.
- `driving-simulator/` is added to the index but not committed, so diffs are taken against S0's snapshot.
- A box is ticked only with its evidence:
  - A1: `SMOKE OK`, or every blocker with its fall-back.
  - A2: the two per-tick lists.
  - A3: the page's tools, disk use and frame times.

### Handoff draft

**What.**
- The game is exported for Android arm64 as six debug presets: the game and five checks. The bridge is cross-compiled by a separate rustup Rust 1.98.1 outside the nix shell.
- It is installed on Google's Android Emulator: API 34, Google APIs, arm64-v8a, Hypervisor.Framework, the Mac's GPU.
- Paths, smoke and district printed their OK lines [or: the blockers]. The game drew its menu.
- On the emulator, `district-contact` has the same whole-state hash as the rustup Mac build at every one of its 4,335 ticks [or: first differs at tick <t>].
- All 38 drives match at every row, at every 60th tick and at the end [or: the list].
- The nix Mac build matches every line but the final hash, which moves with the build id.
- Drawing ran at <f30> and <f120> frames per second (<ms> ms a frame), with the command, machine, date, renderer, cap and GPU mode. These are not phone numbers.
- The project's files are found through `game/data_folder.gd`, which on Android means `user://project/`, where adb copies them.
- `local_home.gd` accepts an Android app's own storage, for the four exported checks only.
- The smoke check's replay is now in a folder of its own.
- New pages: the platforms page and the Android guide.

**How verified.** `$EVID/runs/<ids>/`, holding:
- `setup`, `build`, `export`, `device`, `drives`, `frames`, `mac-before` and `mac-after`;
- `compare.txt` and `blockers.md`;
- the APK checks: zipalign 16 KB, aapt2, apksigner and the scan;
- the ELF checks;
- `test_compare.py`.

The Mac checks, the picture procedure and both drawing caps were run before and after, and R0 is identical.

**Skipped.**
- Real phones, the iPhone, the iPad, Windows and the web (T-2113).
- Store accounts, release builds and signing.
- Packing the data.
- A 16 KB runtime image and API 36.
- `traffic_frames`, which needs a window.
- The Gradle route.
- Any fall-back bridge.
- Loading a device-made replay on the Mac.

## 10. Risks, and questions for the plan reviewer

### Risks

- **gdext on Android is experimental** (its v0.5.5 ReadMe, line 99, issue #470). A2 runs without it.
- **Vulkan through MoltenVK in the emulator may fail.** Godot then falls back to OpenGL ES 3.
- **K's cost is unknown until P and T are timed.** The projection rules of 4.2 bound it.
- **Timing assertions on the emulator:** smoke (`smoke.gd:62`, `:74`) and district (`district.gd:30`, `:108`).
- **The two compilers may differ.** R1 against R0 would show it.
- **Other lanes in the shared checkout.** A Rust, data or game edit during S0-S3, or a `run.sh` import during the export, would spoil the compares. Hence the empty window, the tree hashes, and the `pgrep -x Godot` count before the export and the Mac checks.
- **Disk at 39 GB free, and APK sizes.** The stop rule and D1-D3 cover them.
- **Memory pressure** from the emulator.
- **The sandbox may refuse** Godot, Java or cargo. The session then runs the same command.
- **A `brew upgrade` mid-task.** Revisions are recorded, and nothing is upgraded.
- **Godot may rewrite `export_presets.cfg`.** The committed form is Godot's, after the scan.
- **avdmanager or the emulator may write into the real `~/.android`.** The names are compared before and after; stop and report on any change.
- **The emulator might not register.** Its tests show it reads `ANDROID_ADB_SERVER_PORT`; the connect fall-back covers the rest.
- **Codex runs are limited.**

### Questions

1. A flag of about ten lines in `sim-headless`, off by default, could print the hash after every tick. That would give per-tick hashes for all 38 drives in one pass, with no quadratic cuts, and no change to the build id (sim-server is not hashed: `build.rs:1-7`). It is a Rust change outside this task, so this plan uses cuts. File the flag as a follow-up, or keep the cuts?
2. Is `district-contact` the right per-tick drive? It is the shorter of the only two drives with traffic. The fall-back is `district-red-light`.
3. Is a localisation budget of 20 million cut ticks a side, before asking, the right size?
4. Packing the data for phones is a Limit now. Should a task be filed? That needs the owner's word.
5. Are six presets, one APK each, acceptable?
6. Is `paths.gd` the right place for the Android rule's made-up cases?

## Sources outside the repository, read for this plan

**Godot `4.7.2-stable`:**
- `main.cpp` `:1323-1339`, `:1768-1786`, `:2069-2070`, `:2396-2398`, `:4090-4111`, `:4336`;
- `SConstruct:272-278`, `:1101-1102`;
- `platform/android/export/export_plugin.cpp` `:304-305`, `:799-831`, `:927-984`, `:3040-3153`, `:4376-4434`, `:4500`;
- `export_plugin.h:47-55`;
- `platform/android/os_android.cpp` `:68-83`, `:220-228`, `:501-503`, `:741-752`, `:758-769`, `:771-782`, `:857-859`;
- `core/config/project_settings.h:265`;
- `GodotActivity.kt:96-121`;
- `GodotIO.java:146-164`;
- `platform/android/java/app/src/main/AndroidManifest.xml:44-53`;
- `platform/android/java/app/config.gradle:14`.

**Other Godot and Rust sources:**
- godot-build-scripts, branch 4.7: `build-android/build.sh:10`, `:92-95`.
- godot-docs 4.7: `tutorials/export/feature_tags.rst:153-186`.
- gdext `v0.5.5`: `ReadMe.md:99`.
- The godot-rust book: `toolchain/export-android`.

**AOSP adb:**
- `adb_utils.cpp` (android14-release `:275-321`, where the home is `$HOME/.android`; main is the same).
- `client/transport_emulator.cpp` (main `:47-66`, `:75-77`, `:135-150`, `:166-172`).
- `adb.cpp` (main `:1522-1533`).

**The Android emulator:**
- `platform/external/qemu`, branch emu-master-dev: `android/android-emu/android/emulation/AdbHostServer_unittest.cpp:55-74`.
- developer.android.com, "Start the emulator from the command line": `-port` range 5554-5682, `-partition-size` as the data partition, `-memory` 1536-8192, and `-gpu swiftshader_indirect` as its example of a mode.

**Downloads and indexes:**
- Release assets: `Godot_v4.7.2-stable_export_templates.tpz` (1,281,349,702 B).
- The Adoptium API: Temurin 17.0.21.1+2 for mac aarch64.
- `static.rust-lang.org`: `dist/channel-rust-1.98.1.toml`.
- Google's `repository2-3.xml` and the `sys-img/google_apis` index.
- The Android page-size guide.

## Repository files cited (first 16 hex of SHA-256)

```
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
5ab736783e7eb41c  project/reviews/T-2151/baseline/district-kerb.sample.csv
82af530ca39ec79e  project/reviews/T-2326/plan-1.answer.json
f72b8af16f5968b9  project-tracker/packages/core/src/external.ts
45d360bf3a92faf1  project-tracker/packages/core/src/docshape.ts
993573035a6ab2ae  docs/tooling/documentation-rules.md
8d340d15bfc1dc7e  docs/driving-simulator/modules.md
d423c6f88957012a  docs/driving-simulator/system-model.md
0a86f2678d44acb9  docs/driving-simulator/README.md
cf820df51ff025c8  docs/driving-simulator/sim-game/README.md
7435acdb58dc8503  docs/driving-simulator/sim-game/checks.md
a669f198688950e1  docs/driving-simulator/sim-game/drive.md
939f6ad59bb729da  docs/driving-simulator/sim-game/settings.md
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
6e2c5e001fcef16a  driving-simulator/game/texts.gd
280163c7a42efb26  driving-simulator/game/settings.gd
534a6a315070a5cb  driving-simulator/game/controls.gd
ae326954f2b49a50  driving-simulator/game/tests/smoke.gd
1d111c229a078a76  driving-simulator/game/tests/drawing.gd
3eeebb0e2b1062bf  driving-simulator/game/tests/paths.gd
9b2cb095e90f9418  driving-simulator/game/tests/district.gd
b0595d3527fcb61b  driving-simulator/game/tests/district_route_quiet.toml
19c9aa0af90b3f01  driving-simulator/game/tests/instruments.gd
34eae3c00b08be08  driving-simulator/crates/godot-bridge/src/lib.rs
90234d6f9ae3358d  driving-simulator/crates/sim-core/Cargo.toml
9712426fc0e0465d  driving-simulator/crates/sim-core/build.rs
b230bcb72349bcbf  driving-simulator/crates/sim-core/src/snapshot.rs
05ee9e4c31b0b1de  driving-simulator/crates/sim-core/src/lib.rs
8803f3c8afe3674d  driving-simulator/crates/sim-core/src/replay.rs
bfef682dd824b23e  driving-simulator/crates/sim-server/src/bin/sim-headless.rs
73d6cdf27ebd06dc  driving-simulator/crates/sim-server/src/scenario.rs
8f4cb072d3c2b7c8  driving-simulator/data/scenarios/district-contact.toml
e9ce8b8f8a4014e3  driving-simulator/data/scenarios/district-red-light.toml
486c4856edf12312  driving-simulator/data/exercises/district.toml
5c9afb909d2ceab9  driving-simulator/local/godot-home/Library/Application Support/Godot/editor_settings-4.7.tres   (git-ignored)
```
