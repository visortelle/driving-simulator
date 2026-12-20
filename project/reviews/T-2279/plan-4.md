# T-2279 plan 4: plan 3 with the plan-3 review's corrections

Plan 4 is plan 3 (below) with every point of project/reviews/T-2279/plan-3.answer.json taken in, in the reviewer's terms. Written by the sim-extra session (Claude) on 2026-12-13. Where this section and plan 3 differ, this section rules.

## What changed from plan 3

1. **The unit loops refill the list explicitly (replaces plan 3's item 1, steps 3, 4 and 6).** Changing the unit setting reformats the text dictionary, the instruments and the goal, but it neither changes the epoch nor rebuilds the open list's cached explanations. So, in both the replay phase and the take-over phase, with the drive paused throughout:
   - set the first unit (km/h) before opening the list, then open it through the player's path;
   - for each unit in turn (km/h, then mph): set the unit if it is not already the requested one, then call `_main._fill_fault_list()` (the explicit refill of plan 1 §5.5d);
   - before capturing each picture, assert `fault_list.visible`, `_list_epoch == sim.epoch()`, the shown tick equal to the recorded contact tick, the recorded bits of both speeds, and `_why.text` equal to the expected literal for that unit. The text is not required to change when the requested unit was already selected.
2. **Keep the wait for the row choice's accepted replay epoch before sending the contact seek** (plan 3 item 1, step 2): a seek sent with the preceding epoch is refused (host.rs:248-263).
3. **Take-over order is close, pause, then take over** (plan 3 item 1, step 5, first form). Closing the list resumes the real-time drive, so the check pauses before any live tick can pass, then takes over, then makes the exact-tick assertion.
4. **Distinct picture names per phase:** `contact-replay-kmh.png`, `contact-replay-mph.png`, `contact-takeover-kmh.png`, `contact-takeover-mph.png`; the picture helper overwrites files and manifest entries that share a name.
5. **Layout (corrects plan 3 item 6):** the panel, the item list and the explanation have explicit minimum sizes; the hint word-wraps with a font override and no minimum size. At 960x540, where the panel has little vertical room, the session inspects the rendered explanation and the wrapped hint after layout settles, even when both rectangles fit.
6. **Pages: fixed text values against supplied speeds.** driving-simulator/data/text/README.md:26-29 and docs/driving-simulator/sim-game/settings.md:74-76 say the fixed-value convention ({kmh:N}) applies to every speed in a text. Both gain one sentence: the fixed {kmh:N} values hold numbers the text itself names, while the contact explanation's {mine} and {other} are speeds the simulation supplies, formatted by `contact_speeds` in the player's unit.
7. **Concurrent edits:** keep the compiler and hash checks; edit the latest pages by their content.

---

# T-2279 plan 3: plan 2 with the plan-2 review's corrections

Plan 3 is plan 2 (below, unchanged except where this section replaces it) with every point of project/reviews/T-2279/plan-2.answer.json taken in, in the reviewer's terms. Written by the sim-extra session (Claude) on 2026-12-13. Where this section and plan 2 differ, this section rules; it replaces plan 2's "What changed" item 1 in full.

## What changed from plan 2

1. **The fault list's lifecycle, as the game really runs it (replaces plan 2's item 1).** Direct bridge calls leave an open list visible and main refills it on an epoch change; only the game's take-over action closes the list before it sends the request (main.gd:363-366, 456-460, 482-485, 503-520, 545-546, 573-583; fault_list.gd:68-78). The replay part therefore runs in this order:
   1. Choose the contact row through the game's own row choice. The replay starts 180 ticks before the contact (3909 today) and the list closes. The list stays closed through the lead-in; the check asserts `not fault_list.visible` there and does not reopen it (it would be empty before the contact).
   2. Pause. Seek, while paused, to the recorded contact tick read from contact.txt. Wait, with a bounded clock timeout, until the shown epoch is the new one and the shown tick equals the contact tick exactly.
   3. Open the list through the player's path. Wait until `_list_epoch == sim.epoch()`. Assert `fault_list.visible`, then compare `_why.text` with the expected literal. The sentinel set before opening stays as an extra guard, never the only proof.
   4. For each unit (km/h, then mph): switch the unit, wait for the list to refill (`_list_epoch == sim.epoch()` and the text no longer the previous unit's), assert visible, compare, then capture that unit's picture.
   5. Take over with the game's take-over action and pause at once (or close the list and pause, then take over). Wait, with a bounded clock timeout, until a new live epoch is shown, `replay_start() < 0`, and the shown tick equals the recorded contact tick exactly (replay.rs:142-145): a later live tick can carry the same contact, so a new epoch alone is not enough.
   6. Open the list again through the player's path, wait for `_list_epoch == sim.epoch()`, assert `fault_list.visible`, and compare the explanation in both units as in step 4.
2. **Invalid indices against the contact list too.** `fault_speeds_kmh(-1)`, `(count)` and `(count + 1)` return empty on the one-contact list as well as on a list without a contact, so a getter that clamps an index to zero fails.
3. **Corrected descriptions kept in the plan's text:**
   - same_setup compares the car through its drawn VehicleInfo with the name cleared and explicitly accepts another engine (host.rs:339-398; replay.rs:300-309). The proposed fixture still suits it.
   - Loading a replay verifies it through its last stored key frame; seeking rebuilds the rest when needed (lib.rs:220-232; replay.rs:161-186, 291-330, 409-419). The clock-bounded waits stay.
   - Privacy: the game uses local in-process channels and adds no network access; anyone with access to a compatible local recording can see its speeds, and there is no driver identity check (as for every other field of a recording).
   - The check confines its own files to local/checks/; the launcher run.sh also generates the network, builds the bridge, uses the Godot home and may import script .uid files (run.sh:11-30; README:199-208).
4. **The example reads the district replay with `Replay::from_bytes_on` and the district network**, not `Replay::from_bytes` as in the training-ground example, which would reject it.
5. **The handoff names** the new `contact_speeds` helper in texts.gd and the settings regression (settings.gd:1145-1152) beside the actual window evidence.
6. **Layout:** after layout settles at 1280x720 and 960x540, both the explanation and the hint are visible and inside the viewport, and the rendered text is inspected for clipping in the pictures (they have fixed minimum sizes).
7. **Runs:** each run keeps the fresh-log success check (its own `CONTACT DETAILS OK` plus exit 0) and its frame allowance measured on the actual run. The recorded drives are compared against a stable checkout, with the compiler and source hashes checked before and after.
8. **Refresh:** three sim-game pages changed since plan 2 (T-2269). Current tracker sizes: drive.md 13,070, checks.md 16,626, sim-game README 19,622, traffic README 19,888; the game has 24 checks, 21 headless. The builder re-hashes and edits by current content. T-2088 is in review now.

## Order with T-2280

T-2279 builds first. It documents its getter on drive.md as planned; T-2280's plan 2 then adds the bridge's contract on docs/driving-simulator/modules.md, worded to include `fault_speeds_kmh`.

---

# T-2279 plan 2: plan 1 with the plan-1 review's corrections

Plan 2 is plan 1 (below, unchanged except where this section replaces it) with every point of project/reviews/T-2279/plan-1.answer.json taken in, in the reviewer's terms. Written by the sim-extra session (Claude) on 2026-12-13. Where this section and plan 1 differ, this section rules.

## What changed from plan 1

1. **The replay and take-over parts read only an explanation that belongs to the requested recording and tick (replaces §5.5c and §5.5e to g).** `play_from` queues a request, choosing a row closes the list, `close` leaves the previous explanation in memory, and a seek produces no Finished event to reopen it. So after every seek, choice and take-over the check:
   - waits, with a bounded timeout by the clock, until the shown epoch is the new one and the shown tick is exactly the target tick (or, after a take-over, until `replay_start() < 0` and a new epoch is shown);
   - asserts the list is closed, sets `_why.text` to a sentinel string, opens the list itself through the same path the player uses, and only then reads `_why.text`, which must no longer be the sentinel;
   - takes over only once the shown tick has reached the contact's tick in the replay's epoch, so the taken-over drive holds the contact.
2. **Expected texts are computed independently of the production template.** The check holds the English expected lines as literals with the numbers filled in by the check from the recorded bits: "Your speed: N km/h. Other vehicle's speed: M km/h." and the mph form, so a template with the two places exchanged fails.
3. **Two distinct nonzero speeds are checked.** The district contact's other vehicle is nearly stationary and rounds to zero in both units. The formatting moves into one function, `texts.gd`'s `contact_speeds(pair: PackedFloat32Array) -> String` (fault_list.gd calls it), and the check calls it with [37.5, 12.25]: "Your speed: 38 km/h. Other vehicle's speed: 12 km/h." and in mph "Your speed: 23 mph. Other vehicle's speed: 8 mph.", each expected as a literal.
4. **The contact tick and the recording's end are read, not assumed.** contact.txt gains a second line `end <tick>`; the check reads both and keeps the two moments distinct (the contact at 4089 and the end at 4335 today, by the evidence).
5. **A run counts only with its own success line.** The command line requires both exit 0 and the current run's `CONTACT DETAILS OK` in its own log; the frame allowance (`--quit-after`) is measured on the actual run and written with room to spare.
6. **Layout is checked after it settles.** After two frames with the list open, the check asserts that the explanation label's and the hint's rectangles lie inside the viewport; in the window part the session does the same at 1280x720 and 960x540 and records what it sees in the pictures before item 3 is ticked.
7. **More regression checks:** game/tests/settings.gd (its lines 1145 to 1152 check the shared formatter in a goal and a fault explanation) joins row_gone, exercise and district in §5.6.
8. **More pages and records:** driving-simulator/PROGRESS.md:188-192 (the outstanding contact-speed statement) is updated; the new example joins the checks page's code references beside the existing one (checks.md:22-26); drive.md documents the getter's order (the player's car first, then the other vehicle), its empty result for any other fault, and its empty result for an index out of range.
9. **Registry:** the session registers the code and test paths on the task (the bridge, texts.gd, fault_list.gd, texts.csv, the example, the exercise copy, the check's .gd, .tscn and the script's .uid, and both cargo tests). Item 3 is ticked only after the session's window pictures and comparison are recorded; the handoff says so instead of listing the pictures as skipped.
10. **Before the first edit:** the builder refreshes the hashes of every cited file, records `rustc -vV` and `cargo -V`, and edits the pages by their current content (other tasks in review change them).

---

# T-2279 plan 1: the contact's two recorded speeds in the fault list's explanation, through one bridge getter

I read every file:line myself on 2026-12-13, and the hashes are at the end. No message changes, and neither do the protocol version, the simulation or the data of the recorded drives.

## 1. Still needed

Yes, all of it.
- **The protocol already carries the pair.** `Fault::speeds_kmh: Option<[f32; 2]>` is at crates/sim-protocol/src/lib.rs:484–485.
  - The traffic fills it with the player's speed as the car came in and the other vehicle's speed at that moment.
  - The other speed is 0.0 for a parked car (crates/sim-core/src/traffic.rs:171–177, 479, 485, 495–501).
- **T-2098 (done) proved a client's list carries it bit for bit:** crates/sim-server/tests/scenarios.rs:253–311. The task cites 253–275, which is only the first half of that test.
- **Nothing passes it on.** The bridge's fault getters end at `fault_points` (crates/godot-bridge/src/lib.rs:589–627). game/fault_list.gd:66 adds only `fault.<kind>.why`. Two known gaps record this: docs/driving-simulator/sim-game/README.md:229 and docs/driving-simulator/sim-traffic/README.md:278.
- **No task in review delivers any of it.** Their hunks stay:
  - fault_list.gd: T-2265 and T-2277;
  - texts.csv: T-2265, T-2276 and T-2277;
  - texts.rs: T-2276;
  - the sim-game pages: T-2262 to T-2325.

  Edit in place. Never restore a file from git or from a copy.
- **Order of work.**
  - T-2088 is in progress on drive.md, checks.md, both README pages and sim-core's traffic. Start only after its edits stop.
  - T-2280 also changes lib.rs, drive.md, checks.md and README.md, so build the two tasks one after the other.

## 2. Design

**The bridge** (lib.rs, after `fault_points` at 624–627):
```rust
/// Fault `index`'s two speeds, km/h, as the simulation recorded them for a contact with another vehicle: the
/// player's car's, then the other vehicle's (0 for a parked car). Empty for any other fault or an index out of range.
#[func]
fn fault_speeds_kmh(&self, index: i32) -> PackedFloat32Array {
    self.fault(index)
        .and_then(|fault| fault.speeds_kmh)
        .map_or_else(PackedFloat32Array::new, |pair| PackedFloat32Array::from(&pair[..]))
}
```
- It goes through `self.fault(index)` (1162–1164). So it reads the fault list of the state the timeline shows, as the other fault getters do (1158–1160).
- It does not round or convert, and nothing in the protocol changes. If gdext 0.5 spells the conversion differently, use its spelling.

**The words** (data/text/texts.csv, a new row after `drive.fault_many` at 101):
`drive.contact_speeds,"Your speed: {mine}. Other vehicle's speed: {other}."`
- It uses named places, as the newer `drive.*` rows do (102–108), and the straight apostrophe the file uses.

**The unit** (game/texts.gd):
- New `func speed_text(kmh: float) -> String`. It returns `"%d %s" % [roundi(Settings.speed(kmh, units)), _raw.get("settings.game.units." + units, units)]`.
- `_format` calls it at line 80, and the `name` variable at line 72 goes.
- A speed written into a text (`{kmh:N}`, header 1–4) and a speed from the bridge then follow one rule (game/settings.gd:151–153).
- The header comment names the new function.

**The explanation** (game/fault_list.gd, `open()` at 52–74). Line 66 becomes:
```gdscript
var why: String = texts.text("fault.%s.why" % kind)
var speeds: PackedFloat32Array = sim.fault_speeds_kmh(i)
if speeds.size() == 2:
	why += "\n" + texts.text("drive.contact_speeds").replace("{mine}", texts.speed_text(speeds[0])) \
			.replace("{other}", texts.speed_text(speeds[1]))
_whys.append(why)
```
- The text goes into the existing explanation label `_why` (34–38, 89–91).
- It is formatted when the list is filled: at open, and on a change of epoch (game/main.gd:365–366, 503–506).
- An open list keeps the unit it was filled in until it is filled again. Every `{kmh:N}` explanation already behaves this way, and that is left alone.
- Rows, hints and the map do not change, nor does any crate except the bridge.

## 3. Boundaries (D-0098)

- **Who owns what.**
  - sim-core's traffic decides the two speeds, and the protocol carries them. Neither changes.
  - The bridge passes the shown state's pair on, bit for bit, and decides nothing (system model rule 2).
  - The game owns the unit, the rounding and the words.
- **What the bridge's contract gains:** `fault_speeds_kmh(index) -> PackedFloat32Array`. It returns [player's km/h, other vehicle's km/h] exactly as received, or an empty array.
- **What another client must provide:** the same optional pair for each fault index of the shown state's list, with no rounding or conversion.
- **modules.md has no godot-bridge contract**, so the brief's premise does not hold.
  - Its four hand-written contracts are all sim-core's (modules.md:39–40, 192).
  - modules.md does not change. The getter's contract goes in drive.md's fault list section, on the bridge's own page.
  - Adding a bridge contract to modules.md would be a separate decision.
- **Blast radius:**
  - lib.rs gains about 10 lines. Its measured 1,218 lines (modules.md:61) stay under the guide.
  - texts.gd, fault_list.gd and texts.csv change.
  - No data migrates.

## 4. Performance, authorization, privacy

- **Performance.**
  - One extra getter call per fault each time the list is filled, not per frame.
  - One string format per contact.
  - The simulation, its timing and the frame are untouched.
- **Authorization and privacy.**
  - Nothing goes over a network, and there are no accounts or personal data. The speeds belong to the local drive and are shown only to the person who drove it.
  - Checks write only under `local/checks/`. Evidence stays outside the repository.

## 5. Tests and checks (red first)

1. **New test in `crates/sim-core/tests/texts.rs`: `the_contact_speeds_text_has_both_places`.**
   - The key exists.
   - Its places are exactly `mine` and `other`, found the way texts.rs:877–888 finds places.
   - It holds no `{kmh:` and no `%`.

   It fails before the row exists and passes after.
2. **New test in `crates/sim-core/tests/exercise.rs`: `the_contact_checks_drive_is_the_contact_scenarios_start_and_traffic`.** It follows 84–95 and the helper at 101–115.
   - `Exercise::from_toml` of the copy in item 4 must equal that of data/scenarios/starts/training-ground-125-outer.toml.
   - The copy's traffic must be data/traffic/default.toml with seed 7, which is what district-contact.toml:12 says. The test reads both files.

   If the copy drifts in a way that would make the server refuse the replay, a cargo test now fails.
3. **New example `crates/sim-server/examples/contact_replay.rs -- <run folder>`,** modelled on replay_after_a_fault.rs.
   - Write the district's pack into `<run>/worlds/`, as scenarios.rs:31–51 does.
   - Load data/scenarios/district-contact.toml and run it through a `Host` in lockstep. Read the client's list from each state, as scenarios.rs:282–285 does.
   - Assert that the list is `[vehicle_contact]` with `Some` speeds. Assert that it equals `host.sim().faults()` in tick, kind and the bits of the speeds (scenarios.rs:268, 288–300).
   - Write `<run>/district-contact.replay`, using `Control::GetReplay`.
   - Write `<run>/contact.txt` as `<tick> vehicle_contact <mine bits %08x> <other bits %08x>`, and print both speeds as decimals.
4. **New copy of the exercise, `game/tests/district_contact.toml`.**
   - Its header is like district_route_quiet.toml's.
   - Contents: `key = "district"`, `speed_limit_kmh = 50.0`, `start = { x_m = 4.875, z_m = -125.0, heading_deg = 0.0 }`, `goal = "free"`, `traffic = { data = "../../data/traffic/default.toml", seed = 7 }`.
   - The bridge reads the traffic from the exercise file (lib.rs:1195–1199, 1215–1219).
   - The game's default vehicle, rules and profile already match the scenario's (main.gd:30–36; district-contact.toml:6–12).
   - `same_setup` compares exactly the car, exercise, rules and world (crates/sim-server/src/host.rs:339–398).
5. **New check `game/tests/contact_details.gd` and `.tscn`,** in run-folder form, modelled on game/tests/row_gone.gd (19–37, 131–135, 182–190).
   - a. **Red run.** If `_sim.has_method("fault_speeds_kmh")` is false, print `CONTACT DETAILS FAIL the bridge has no fault_speeds_kmh`. This is what the old build prints.
   - b. **A fault without speeds.**
     - Start "free", reset, then move off without looking (row_gone.gd:39–53).
     - `fault_speeds_kmh(0)` must be empty, and the open list's `_why.text` must be exactly `fault.observation_moving_off.why`.
     - Indices -1 and 1 must give empty arrays.
   - c. **The contact.**
     - Call `start_exercise("district", "res://tests/district_contact.toml")`, pause, then `play_replay("<run>/district-contact.replay")`.
     - Wait up to 120 s, by the clock rather than by frames. The server runs the whole replay once to check it (lib.rs:224 and the doc comment above it).
     - Call `play_from(replay_end, epoch)` and open the list. Expect all of these:
       - exactly one row, kind `vehicle_contact`, at the tick in contact.txt;
       - `fault_speeds_kmh(0).to_byte_array()` decodes (`decode_u32` at 0 and 4) to the bits in contact.txt;
       - `_why.text` equals the contact's explanation, a newline, then `texts.text("drive.contact_speeds")` with both places filled in by the check itself as `"%d %s" % [roundi(v), texts.text("settings.game.units.kmh")]`;
       - the text contains "Your speed" and "Other vehicle's speed";
       - the open list ends inside the window.
   - d. **Units.**
     - Call `_main.settings.set_value("game", "units", "mph")`. A check's main keeps its settings in memory (main.gd:177–182). The change reaches the texts through main.gd:1037–1039 and 1059–1060.
     - Fill the list again and expect `roundi(v / 1.609344)` with "mph".
     - `exercise.emergency_stop.goal` must read "40 km/h", then "25 mph". This covers the change to `_format`.
     - Set the unit back to km/h.
   - e. **Replay.** Choose the row with `chosen.emit(0)`, pause, and wait for the new epoch. Then call `play_from(<contact tick>, epoch)`. The bits and the text must be the same.
   - f. **Take-over.** Pause, call `take_over()`, and wait until `replay_start() < 0`. The bits and the text must be the same.
   - g. **Window only.** Save `fault-list-contact-kmh.png`, then `fault-list-contact-mph.png` in mph, and the manifest, into `<run>/pictures`, as row_gone.gd:90–95 does.
   - h. The check ends with `CONTACT DETAILS OK …` and exit 0, or `CONTACT DETAILS FAIL …` and exit 1.
6. **Regression checks.** `row_gone`, `exercise` and `district` all open the list or read its rows. Run each with its command from checks.md; row_gone's are at 101–106.

**Commands,** run from `driving-simulator/`:
```sh
mkdir -p local/checks && run="$(mktemp -d "$PWD/local/checks/contact_details.XXXXXX")" && nix develop .. --command cargo run -q --example contact_replay -- "$run"
./run.sh --headless --log-file "$run/contact_details.log" res://tests/contact_details.tscn --quit-after 40000 -- --run-dir="$run"
```
The checks.md row records the frame count the full run needed, with room to spare.

**Also run** inside `nix develop`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace --no-fail-fast`.

**Window part, for the coordinating session.** Codex cannot open a window.
- Repeat both commands in a fresh folder, with `--resolution 1280x720` in place of `--headless`.
- Then repeat them in another fresh folder with `--resolution 960x540`.
- Look for `verified fault-list-contact-kmh.png`, `verified fault-list-contact-mph.png` and `CONTACT DETAILS OK`.
- Compare the numbers in the pictures with the decimals the example printed.
- At 960 by 540, the hint under the explanation must still be inside the window. If it is not, report it as a finding; this task does not redesign the panel.

## 6. Evidence and the recorded drives

- **Evidence folder:** `/Users/visortelle/.local/state/awsmdb-sim-extra/codex/T-2279/`. It gets:
  - a copy of every touched file, taken before the first edit;
  - each command's log, with `exit=$?` written to a file;
  - both red runs (the texts test, and the check on the old build);
  - contact.txt and the check logs;
  - the drive comparison, the documentation lint and `track check`.
- **The build id does not change.** No file under sim-core's or road-network's `src/` changes, and neither does any manifest, Cargo.lock or build.rs. Those are the build id's inputs (crates/sim-core/build.rs:38–54).
- **All 38 recorded drives stay the same.**
  - Run every `data/scenarios/*.toml` through `sim-headless` before and after. The output must be byte-identical.
  - No other lane may edit between the two runs. T-2088 is changing traffic.rs today, so take both runs after its edits, or the comparison does not count.
- **Game checks in checks.md that this affects:** contact_details (new), row_gone, exercise and district. Each must print OK.

## 7. Pages and handoff draft

**Pages.** Each must stay under 20,000 by the docs.size measure in `track check`. Run the documentation lint after each one.
- **docs/driving-simulator/sim-game/drive.md** (12,874 now). In "The fault list" (170–188), after "The explanation appears below the list." at 174, add two points:
  - For a contact with another vehicle, the explanation ends with both speeds the simulation recorded, the car's and the other vehicle's, in the chosen unit. They are the same in replay and after a take-over.
  - The bridge's `fault_speeds_kmh` passes the pair on as the state carries it. The game does the rounding and the unit conversion.
- **checks.md** (15,936 now):
  - a row after row_gone's at 94;
  - the two commands and the window part after row_gone's (101–110);
  - `contact_details` added to the run-folder sentence at 62.
- **sim-game/README.md** (19,658 now, the closest to the limit):
  - delete the known gap at 229;
  - after 96, add rule 44 if it fits: "A contact's explanation gives both recorded speeds in the chosen unit, the same in replay and after a take-over. <!-- T-2279 -->";
  - at 140, add one to the number of checks and one to the number that run without a screen, starting from whatever the line says at the time;
  - if rule 44 would take the page past 20,000, leave it out and say so.
- **sim-traffic/README.md** (19,888 now): delete the known gap at 278.
- Run `project-tracker/track docs touch T-2279 tech <page>` for each of the four pages.

**Handoff draft.**
- *What:*
  - the bridge getter `fault_speeds_kmh`;
  - the new text `drive.contact_speeds`;
  - `speed_text` in texts.gd;
  - the speeds line in a contact's explanation;
  - the example `contact_replay` and the exercise copy `district_contact.toml`;
  - the check `contact_details` and two cargo tests;
  - four pages.
- *How verified:*
  - The texts test failed first, then passed.
  - The check failed on the old build, then passed headless in km/h and mph, in replay, after a take-over, for a fault without speeds and for an index out of range.
  - The bits match the example's, and the example's match the simulation's.
  - row_gone, exercise and district pass.
  - fmt, clippy and the workspace tests pass.
  - All 38 drives are byte-identical.
  - The documentation lint and `track check` pass.
- *Skipped:*
  - The window pictures, which are for the coordinating session.
  - An open list does not change unit until it is filled again. That is unchanged behaviour.
  - modules.md has no bridge contract to extend.

## 8. Citations and hashes

Every file:line above comes from my own read today. These are the first 16 hex characters of each file's SHA-256, taken at 2026-12-13T07:38Z:
- b0b9d7ef3d7d45e3  driving-simulator/crates/sim-protocol/src/lib.rs
- c73a0eb6b1001d95  driving-simulator/crates/sim-core/src/traffic.rs
- 34eae3c00b08be08  driving-simulator/crates/godot-bridge/src/lib.rs
- 34eeb3df43e9cb5b  driving-simulator/crates/sim-server/src/host.rs
- e7d807ffc522ac51  driving-simulator/crates/sim-server/tests/scenarios.rs
- 0b7253e6a9e814cf  driving-simulator/crates/sim-server/examples/replay_after_a_fault.rs
- b7476cd367309b49  driving-simulator/crates/sim-core/tests/texts.rs
- efc4539901911372  driving-simulator/crates/sim-core/tests/exercise.rs
- 9712426fc0e0465d  driving-simulator/crates/sim-core/build.rs
- 13f9677899b5295c  driving-simulator/game/main.gd
- 4f289ba617bb0637  driving-simulator/game/fault_list.gd
- 6e2c5e001fcef16a  driving-simulator/game/texts.gd
- 280163c7a42efb26  driving-simulator/game/settings.gd
- c0d3e270514854a6  driving-simulator/game/tests/row_gone.gd
- b0595d3527fcb61b  driving-simulator/game/tests/district_route_quiet.toml
- c9f79907ff73ce4f  driving-simulator/data/text/texts.csv
- 8f4cb072d3c2b7c8  driving-simulator/data/scenarios/district-contact.toml
- a6333967bd7758ef  driving-simulator/data/scenarios/starts/training-ground-125-outer.toml
- d7669485c731f6cc  docs/driving-simulator/sim-game/drive.md
- 001dee393e0184ed  docs/driving-simulator/sim-game/checks.md
- fa6ed1053121af7a  docs/driving-simulator/sim-game/README.md
- 0b9e3667ebe33fee  docs/driving-simulator/sim-traffic/README.md
- 8d340d15bfc1dc7e  docs/driving-simulator/modules.md
- 8552dac7ceadea49  project/tasks/T-2279.md
