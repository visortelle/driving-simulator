# Pictures for T-2209

Taken by the game's screenshot run, 1280 by 720, through the guarded script of the builders' rules: before any edit
on 2026-12-11 at 22:45Z (43 pictures, the run took 82 s), and after the build on 2026-12-12 at 05:30Z (45
pictures, 84 s). The two runs' logs hold the same five `SETTINGS SCREEN` lines and no script error. In both, full
screen and windowed were not taken within 20 s, so neither run wrote `settings-full-screen.png`.

Kept here, the sedan's four from both runs, compared by eye, and the two new ones:

- `before/view-behind.png` and `after/view-behind.png` (ticks 211 and 209): the sedan from behind is the same, its
  body, its cabin and its rear lamps, with the brake lamps dark, the reversing lamps grey and the left indicator lit.
- `before/view-driver.png` and `after/view-driver.png` (ticks 243 and 239): the driver's seat is where it was, and
  the bonnet's edge stands on the same pixels. Only the indicator's flash differs, lit in one and dark in the other,
  since the views are taken on a timer while the car drives.
- `before/view-top.png` and `after/view-top.png` (ticks 273 and 270): the sedan from above is the same.
- `before/exercise-free-start.png` and `after/exercise-free-start.png` (both tick 31): the same picture.
- `vehicle-three-axle-side.png`, new: the tests' vehicle of three axles standing, from its right side, from 7.5 m
  away. The cab is on the right, its windscreen sloped back by its glass part's inset, and the cargo box behind it,
  with the frame under both. Its three right wheels stand in front, two under the cab and one under the box, and
  the left wheels show beyond them.
- `vehicle-three-axle-rear.png`, new: the same vehicle from behind its rear right corner, low. The six rear lamps
  stand on the rear face at the file's height, 1.10 m, from left to right: indicator, brake, reversing, reversing,
  brake, indicator. The right rear wheel shows its two tyres side by side; on the left rear wheel the gap of 4.8 cm
  between them is hidden at this angle. The two right front wheels, one tyre each, are beyond.

What they do not show: a frame's drawing time, which needs a window and is not measured; and the sedan from its side,
which no task asks for now (below). That every part, tyre and lamp stands where the description puts it is shown by
the vehicle model check without a screen (`driving-simulator/game/tests/vehicle_model.tscn`).

The text above is the builder's (`pictures-README.md` in its lane); the coordinator copied the pictures on
2026-12-12 and changed one phrase. T-2248 asks for "at least one picture that shows the driven vehicle from the side
with every wheel of that side in view": `vehicle-three-axle-side.png`, taken by every screenshot run since this
task, shows that, so T-2248 is handed off as delivered by it. Its words do not ask for the sedan.
