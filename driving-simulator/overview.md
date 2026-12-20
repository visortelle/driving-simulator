## Target platforms

- PC
- MacOS
- iOS mobile devices
- Web
- Android mobile devices
- Android tablet devices
- Gamepad support
- Steering devices support is planned
- VR in future is planned

## Technical implementation

- Cross-platform
- Loads fast. Assets and other data streaming should be supported.
- Works fast even on old devices.
- Multi-player not planned in initial version, but planned for future.
- It should be possible to record and store replays. During replays it should be possible to enter driving mode from any timepoint in the replay.

## Graphics

The game is in 3D, with ability to make camera view 2D like top view or isometric.

The visual style should require simple graphics, but look beautiful. 

I like the Mirrors Edge game visual style. We can target it for buildings, cars and characters.

Models should be simple, but light should looks perfect, but be not too GPU hungry.

For old devices and autonomous VR devices, we can target graphics similar to SUPERHOT game detalization.

## Sounds

- For start let's use some simple ones. Maybe we could implement a simple synth engine for it, or take some existing midi GM engine or something similar, used for simulating retro games sounds.

We should use git LFS for graphics, sound assets, and other heavy assets.

## Controls

- Physics should be realistic for driving and car behavior model. Different cars should have different values for tweakable parameters. 
- Physics should work performant enough on old devices and autonomous VR devices. So it's should be realistic, but performance has priority over how realistic it should be.
- At the same time, damage engine is not important at this moment. We can implement a simple one.
- It should be possible to control all the car controls - pedals, steer, radio and music playing, lights, etc.

## Localiation

The game should be available on all major languages.

## Real world integration

- The source for real world roads is Openstreet map. We sould have own engine which can draw similar maps to openstreetmap, taking it's data format as input. Try to find opens-source ones first.
- We should prepare cities and regions in our format with pre-calculated. Over time we'll improve detalization of simulation, by adding new mechanics and pre-generating city or region related precalculated dumps for them. The cities and regions will be downloadable by users.
- We should have some engine which pre-calculates road traffic lights timings for different day time, seasons (winter, summer, etc).
- For seasons and weather, we should collect real data per specific region or/and city.
- We shouldn't use real car models, but something similar to them, emulating sedan, family universal, bus, maybe a few more.
- We should have AI engine for pedestrian and drivers.
- We should simulate real driving traffic conditions. We should be able to collect this data per city per week day per hour, per month from somewhere and update this database over time.
- We should have for random events like some driver . We should have it's configuration exposed in settings.
- For driving rules we should collect real driving rules in a specific country from official driving rules documents. We should have engine which detects violations. For each type of violation we should have be able to prepare presets for how the violation is serious. Like how many yellow points or red points per violation.
- We should take into account driving conditions in driving styles in different countries and cities. I mean - are drivers really stop on pedestian cross walks, are drivers follow speed limits. There are written rules and there are . We should make research on each of them and store this data in some universal format we'll later reuse.
- For the first version we may target 3-5 cities in different countries with different driving rules. The goal is to take most different driving rules and weather conditions, driving styles.

## Product

- if we support a single account across platforms with activity history, settings, etc., how buying the game works across different platforms?
- think about how we could sale it and marketing strategy
