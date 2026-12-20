# Pictures for T-2203

Taken on 2026-12-09 at 20:47Z by the game's screenshot run (39 pictures, 1280 by 720), after the task was approved.
Another task's window was open then; it adds tests and changes nothing the game draws. Four of the pictures are
kept here.

What they show, compared by eye with the pictures of 2026-12-08, from before the task:

- `view-behind.png` and `exercise-free-start.png`: the sedan from behind looks as before.
- `exercise-free-above.png`: the sedan from above looks as before.
- `menu-vehicles.png`: the vehicle menu lists the family sedan with its mass, wheelbase, power and drive, read by
  the new parser.

What they do not show: the wheels. The run draws the car from three views: from behind and above it, from the
driver's seat, and from above (`driving-simulator/game/main.gd:41`). In each the body hides the wheels, before this
task and after it. Four more pictures look at the district from fixed places and are not pictures of the car
(`main.gd:1043-1051`). I looked at five of the 39 pictures; the others I know by their names and by that function.

That the wheels are drawn at the size, the place and the turn the simulation gives is shown only by the wheels check
without a screen (`driving-simulator/game/tests/wheels.tscn`). A side view is asked for by T-2248.
