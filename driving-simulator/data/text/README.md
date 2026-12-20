# Texts

`texts.csv` holds the game's texts that explain the exercises and the faults, one row per stable key and one column
per language (`en` today; a translation adds a column, for example `de`). The keys:

- `exercise.<key>.name` and `exercise.<key>.goal`, for every file under `data/exercises/` (its `key`);
- `fault.<kind>.what` (a short name) and `fault.<kind>.why` (one plain sentence) for every kind of fault
  (`FaultKind::key` in `crates/sim-core/src/rules.rs`);
- `tier.yellow` and `tier.red`;
- `route.<left|right|straight>.<signal|stop|give_way|junction>` for a route's instruction at a junction ahead
  (`junction` where its path has priority or no control), `route.bend` where the road only bends, `route.end` for
  pulling up at the end (`Instruction::key` in `crates/sim-core/src/route.rs`), and `route.off` while the car is
  off the route (the bridge's `route_instruction`);
- `menu.<...>` for the game's menu: its headings, rows, notes and line of keys (`game/main.gd`), and
  `mode.<key>.title` and `mode.<key>.description` for every mode of `data/modes/modes.csv`;
- `settings.<...>` for the settings' screens (`game/settings_menu.gd`): `settings.<page>` and `.what` for a page,
  `settings.<page>.<key>` and `.what` for a setting, `settings.<page>.<key>.<value>` for a value of a choice, and
  the shared rows, notes and messages (the settings themselves are described in `data/settings/settings.csv`);
  `language.name` is a language's own name, in its column;
- `control.<...>` for the Controls page (`game/controls_menu.gd`), whose controls are described in
  `data/settings/controls.csv`: `control.<action>` for a control, `control.group.<group>` for a heading,
  `control.fixed.<reason>` for why a control cannot change, `control.button.<name>` and
  `control.axis.<axis>.<plus|minus>` for the gamepad's inputs, and `control.list.<action>` for what an input does in
  the open fault list.

The game reads it at start (`game/texts.gd`). A fixed speed uses `{kmh:N}`, with N in whole km/h.
In `drive.contact_speeds`, `contact_speeds` fills `{mine}` and `{other}` with the speeds the simulation recorded
for the player's car and the other vehicle, in the chosen unit.

`crates/sim-core/tests/texts.rs` checks that every exercise, every kind of fault, every
instruction a route can give, every text of the menu, every setting but the controls page's bindings, every control
and every mode has its texts. Fields with commas are quoted, and a quote inside a field is doubled. The texts
describe practice on a training ground; none of them may state or suggest that the game helps to pass an exam,
saves lessons or counts toward a licence.
