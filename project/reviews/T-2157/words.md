# The owner's words on weather and the time of day

Kept verbatim, with the day and the time the message arrived (UTC; the transcript has 15:02:56Z), as the session
awsmdb-61 received it in the chat. Spelling is the owner's.

## 2026-12-06, 15:03Z

> We should have an optional weather and day statge (night, twitlight, day, etc) panel, which allows to switch weather
> and day time.
> We should handle weather switch fast (in about 10 seconds it should be able to swtich from snow to heat sun, day to
> night, etc).
>
> If we had rain a few minutes ago, and switched to cold weather, the road should get icy characteristics, etc.
>
> The city also should react to that - nigh lights should be enabled near twitlight and some more at night.
>
> The driving rules of enabling lights on vehicles also should react to it.
>
> In sunlight under some angle, the driver doesn't see road well, until he'll won't take sunglasses on or do something
> similar. We should somehow handle it and visually handle it in beautiful way.
>
> Road and other applicable characteristics should also change accordingly to weather and temperature.

## What the session reads into them (told to the owner in its report of 2026-12-06; the owner has not confirmed these)

- The weather and the hour belong to the simulation, not only to the picture: the road's grip changes with them, the
  rules on lights are judged by them, and a replay must show the same weather and the same grip.
- "Optional panel": a panel the player can show and hide, with which the hour and the weather are set while driving
  freely. In a judged drive the weather is set when the drive starts and stays; this follows the plan's ground rule
  that scored drives lock the settings that could change a result. The design says so, and the owner may say
  otherwise.
- "In about 10 seconds": what is seen (the sky, the light, the rain or the snow) changes over about ten seconds. The
  road keeps its own memory: rain leaves it wet for minutes, and frost on a wet road makes ice, as the owner wrote.
- "Sunglasses or something similar": one control (a sun visor or sunglasses) that takes the glare away; the glare
  itself is drawn from where the sun stands and where the driver looks.
- This is a design first, as with the vehicles and the controllers, because it changes the simulation, the rules,
  the other drivers, the city's look and the cost of a frame on a weak phone.
- The plan had weather in a later stage (the whole city). The design moves forward; the building follows the work
  the owner asked for earlier the same day, unless they say otherwise.
