# The designed city: what it covers, and how the game's world grows to hold it — a plan (draft 3, revised after the second model's second review)

Written 2026-12-08 for the owner's request of that day: "Let's plan the city design more. It shouldn't be absolutely
flat. There should be variety of roads, lane widths, types, bridges, on and under land parkings, tunnels, squares,
round squares, cyclist roads, trees, one direction roads, etc. You research and then Plan all the possible stuff here to
our city could cover as much driving situations as possible." (2026-12-08T16:15Z), and "Don't forget about
railroads." (16:42Z), and "Don't forget about random cats and dogs, birds, human crowds. Human should be different -
old and slow, normal, disabled, fast and less predictable kids, drunk people, etc." (16:44Z). Later that evening: "Btw, I noticed that we don't have collision detection at this
moment. Is it planned?" (18:24Z), "Also what about road borders? It should be handled correctly and physics also should
work here." (18:27Z), and "There are road borders of different height and size. Research the real world usage and add
it to our city model." (18:28Z).

Status: **draft 3, 2026-12-09, reviewed: the second model's third round answered build**
(`project/reviews/T-2233/plan-3.answer.json`; rounds 1 and 2 answered revise). The verdict covers the situations, the
districts, the order of work and sections 5 and 6; section 3's options are reviewed by T-2234 and T-2241. What records the owner's words or facts read is filed
(section 7), on the owner's words of 2026-12-08T20:44Z: "Do what is clear and plan for later what requires review
from me or another model." The rest waits for the reviews and answers of section 8. The research it rests on is in
`research_notes/city-design/`; what the game holds today, with file and line, is in
`research_notes/city-design/inside-read.md`; the full coverage matrix is in `city-coverage.md`.

## In short

The city is planned from the driving situations a learner must meet, not from a list of nice features. Each situation
gets a row: which countries' tests ask for it, what the road must hold, what the game judges, who else is on the road,
and whether the game can hold it today. A feature that serves no judged situation is scenery.

Today's world is flat, on one level, with straight streets meeting at right angles and one lane width. So the work goes
in the order of what each step costs the game's core: first what is only new data (more one-way streets, more lane
widths), then curves, roundabouts and squares on the flat, then hills, then roads over roads (bridges, tunnels, car
parks on several floors), then new road users (people on foot, cyclists, buses, trams, trains), and scenery throughout.
Districts and exam routes are named by the situations they cover, and a check reports which situations have a place,
which can be driven and which are judged.

## 1. What the city must cover

The matrix in `city-coverage.md` has 90 rows: 20 manoeuvres, 13 junction situations, 14 lane and road situations, 9
hills, bridges, tunnels and car parks, 14 road users, 5 zones and squares, 7 others, and 8 road borders and solid
things. Each row is tagged with the countries whose test, official syllabus or highway code names it (the EU, the UK,
Germany, Poland, France, the Netherlands, two US states, Japan), rebuilt by a script from the research's source cells
(section H by hand from the borders research) and corrected after the review so that each country keeps its source's
qualification (training only, an option, a condition, Japan's closed course), so the matrix stays true whichever country comes first (D-0164 is open); what I added from memory is marked
"background, not read", and the owner's words are kept apart from my expansion of them. Today 2 rows exist, 26 exist
in part, 61 are gaps and 1 is not a place. 41 rows need new road users, and 36 of those need neither hills nor bridges;
83 rows need a judgment that does not exist yet, or a detector that must reach a new place.

Three findings of the research change what matters most:

- The new EU driving-licence directive (2025/2205; its dates, applying from about 2029, were read only in search summaries) adds cycle lanes, overtaking people on
  bicycles and on foot with room, blind spots, opening the door with the far hand, following road signs, and reacting
  to hazards "met by chance, or on a simulator". The game makes no claim about exams (rule 11); the content is still
  what learners will meet.
- Poland plans to end the yard part of its test on 1 January 2027 (if its law passes); the yard stays in training, so
  the manoeuvre ground keeps its place but not its priority.
- No test document read names mini, turbo or signalled roundabouts, multi-storey or underground car parks, or school
  speed zones; they are in the plan because the owner asked and because learners meet them every day.

### The features the owner named, and the situations each serves

| Owner's word | What it becomes | Situations it serves (matrix groups) |
|---|---|---|
| not absolutely flat | terrain with hills and a valley; roads with heights along them | hill starts, parking on a hill, long descents, crests that hide the road, junctions on a slope |
| variety of roads, lane widths, types | road classes from home zone to expressway; lane widths per lane and changing along a lane | narrow streets with parked cars, lane choice on wide roads, lanes that end or are added, rural roads, fast roads |
| bridges | roads over rivers, rails and roads; a narrow bridge with priority | priority over a narrow bridge, roads over roads, wind and ice later |
| on and under land parkings | surface car parks, a multi-storey car park, an underground car park | bay parking, ramps with turns, low headroom, pillars, barriers, darkness, one-way aisles |
| tunnels | a short underpass, a long tunnel under the hill | lights on, no overtaking, keeping distance, the eye's adaptation, emergency lay-bys |
| squares | a market square with circulation and parking; a shared-space square | slow driving among people on foot, giving way without lines, finding a gap |
| round squares | roundabouts: mini, single-lane, multi-lane, turbo, signalled; a large circular square | giving way on entry, lane choice, signalling, exits |
| cyclist roads | painted cycle lanes, protected tracks, contraflow cycling in one-way streets, cycle streets, advanced stop lines | turning across a cycle lane, overtaking a cyclist with room, not stopping in a cycle lane |
| trees | street trees, avenues, parks, forest | sight lines at junctions, shade and light, roadside obstacles; the city's look |
| one direction roads | one-way streets and one-way systems, contraflow lanes | lane position for turns, entering against the flow (no entry), finding the way |
| railroads | a railway line across the city with a station; level crossings of every kind (full barriers, half barriers, lights only, open crossings with a cross sign, a crossing in a queue, a second train coming); a low railway bridge over a street; roads over the railway; sidings across roads in the industrial district; tram lines in the streets | stopping before a crossing when lights flash or barriers fall, never stopping on the tracks, not entering without room beyond, looking both ways at an open crossing, no overtaking near a crossing, height limits under a rail bridge, the station's pick-up and taxi rank |
| road borders of different height and size | each edge of a road names its border: flush kerbs at crossings and driveways, kerbs that can be driven over, full kerbs, bus kerbs, island kerbs, the aprons round a roundabout's centre, verges, drop-offs, ditches, rumble strips, guard rails, concrete barriers, parapets, walls, bollards; each with its kind, height, face and width as a country's data (`research_notes/city-design/borders.md`) | turning and driving without touching or mounting the kerb, parking at the kerb, dropped kerbs and footway parking, islands and hatched areas, rural edges, the hard shoulder |
| collision detection, physics at the borders | every solid thing has a shape in the simulation: pavements and islands as raised ground, barriers, walls, posts, signs, signals, buildings and trees as fixed shapes; a wheel that meets a kerb's edge and face | hitting an object (a new fault), the feel of a kerb, a crash seen again in the replay |

## 2. The order of work: two tracks, each ordered by what it costs the game's core

The tiers below are kinds of change. They run on two tracks that do not wait for each other:

- **The ground:** data on today's model (tier 0), then geometry on the flat (tier 1), borders and solid things on the
  flat (1b), heights (tier 2), then roads over roads (tier 3). Each step needs the one before, except 1b: its first
  steps need only today's model, whose district has one kind of kerb, drawn 0.12 m high.
- **The road users** (tier 4): people on foot need only today's zebras and junctions (their design, T-2109, is already
  planned as p1 in the first slice), and signalled crossings also need step 1's crossing tied to its signal; cyclists, buses and trams need tier 1's lane kinds; trains need tier 1's level
  crossings. Of the 41 matrix rows that need road users, 36 need neither hills nor bridges.

Scenery runs beside both. Each step ends with something drivable and judged, on test networks first; the hand-drawn
district (T-2114) and the city (T-2116) use whatever is built. Which track leads is the owner's choice (question 4 in
section 8). My recommendation: first 1b's two steps that fix what the owner noticed in today's district (kerbs the
wheels feel; buildings, posts and signals that are solid), beside the design of people on foot, which is already next
in the slice; then the road model's design. Road users hold the most rows that tests judge (giving way, crossings,
cyclists, buses, trams, level crossings, animals), so their track stays close behind.

A tier gives places. A situation can be driven and judged only when its road users (tier 4, or today's traffic and
parked vehicles) and its judgments exist too: the matrix counts those apart, and each new judgment comes with the task
that needs it.

| Tier | What it adds | What it changes in the game | Places it makes possible |
|---|---|---|---|
| 0. Data on today's model | more one-way streets and systems; lane widths chosen per street; more junction controls and signs where the vocabulary has them; parking stretches; speed zones; routes | the district description and the generator (one lane width per district today); the clearance and queue judgments its rows need are new work in the fault engine, and traffic by the hour is a new form of the traffic's data | one-way systems, narrow and wide streets, unsigned junctions with the country's default priority, parked cars to pass or to move off behind |
| 1. Geometry on the flat | curved streets; junctions at any angle (Y, staggered); lanes whose width changes (tapers, lanes added and dropped); U-turns; slip lanes and islands; roundabouts as rings of lanes; squares; new lane kinds (cycle, bus, tram track, car-park aisle, hard shoulder) and new areas (square, shared space, pedestrian zone, home zone, school zone, car park); signs as data; a crossing tied to its signal | the network's types (widths per point, lane kinds, area kinds, U-turn), its check, the pack's version, the map's walk (bounded before rings), the generator or a new authoring tool, the fault engine's new judgments, the give-way table at merges | roundabouts of every kind, squares, cycle and bus lanes, lanes that end, Y and staggered junctions, home zones, school zones, signalled crossings |
| 1b. Borders and solid things on the flat | each edge's border with its kind and height; pavements, blocks and islands as raised ground; barriers, posts, signs, signals, buildings and trees as fixed shapes; a wheel that meets a kerb's edge and face; buildings placed by the city's data instead of the drawing | the physics world is built from the pack, not one plane; the vehicle's wheel contact; the fault engine's kerb and object judgments; the game draws buildings from the data | touching and mounting kerbs, parking at the kerb, islands and hatched areas, barriers, hitting an object |
| 2. Heights | heights along every lane and junction; terrain; the physics ground built from the city instead of one plane; slopes in the vehicle model | points become (x, y, z); the map locates in three dimensions; the simulation's ground; the vehicle model's slope cases named in its spec; the game draws heights | hill starts, parking on a hill, long descents, crests, junctions on a slope |
| 3. Roads over roads | bridges over roads and rails, tunnels and underpasses, grade-separated junctions, multi-storey and underground car parks | the map tells two surfaces over one place apart by height; solid objects the car can hit (pillars, walls, barriers); the camera and the light under a roof | bridges, tunnels, interchanges, car parks on several floors |
| 4. New road users | people on foot (T-2108/T-2109 exist), cyclists, buses that stop and pull out, trams, trains at level crossings (timetabled on the fixed clock, and the crossing's lights and barriers driven by the train's approach), emergency vehicles | the traffic's model, the give-way table, the faults that need another road user | crossings, cyclists, bus stops, trams, level crossings, emergency corridors |
| S. Scenery | buildings by district, trees, street furniture, landmarks, water | the game's drawing; solid roadside objects are the simulation's | the city's look; sight lines; orientation by landmarks |

Why the ground track runs in this order: each step is drivable without the next, and each needs the one before (a car
park needs heights and levels; a roundabout needs the bounded walk and widths). The most expensive structural step, roads over
roads, comes after heights so that a bridge is a height problem first and a level problem second.

## 3. The road model: what changes, and the options (provisional, for the design task)

The rule for every new geometry: **the city's build tool may use any mathematics; the game at run time uses plain
arithmetic on what the tool wrote.** Curves, heights and road surfaces are worked out when the city's pack is built and
stored as dense points and triangles; the simulation never evaluates a spiral or a sine. This keeps rule 21 (plain
arithmetic) and rule 4 (the same inputs give the same states) without limiting the city's shapes.

Concern by concern (the research file `research_notes/city-design/representation.md` holds how other formats do each, with sources):

1. **Heights along a lane.** Options: a height at every centre-line point (how perception and traffic maps do it); a
   height profile over the distance along the lane with breakpoints of its own (how road-design formats do it: straight
   grades joined by smooth vertical curves); heights read from a terrain grid. Provisional, as the research ranks them:
   the profile over distance, written by the build tool, because cutting the centre line never touches it, so rule 13
   holds by construction; a terrain grid only for the ground off the road, fitted to the roads' edges.
2. **Two surfaces over one place.** Options: every vehicle carries the lane it is on (identity first); an integer level
   on every lane and every grid entry, changed only on lanes drawn as ramps at a stated point; a height window over the
   grid's candidates; a nearest search in three dimensions. Provisional, as the research assesses them: identity first,
   levels for finding the lane again after the car has left it, the height window as a check in test builds. Choosing a
   level then never compares two heights, so it is exact on every device. Its cost: level changes are drawn by hand and
   checked by the build tool, and a spiral ramp needs one level step per turn. The car's height from the physics is
   known, so a height window alone would also work for the player's car; at the foot of a ramp it needs a rule that
   prefers the current lane. The design task chooses, with the second model's review.
3. **Curves.** Dense polylines from the build tool; the map already handles them and rule 13's tests already give lines
   with a point every metre. Cost: memory for points, counted in the performance note.
4. **Widths that change.** A width profile over the distance along the lane, like the height; a lane added or dropped
   starts or ends at width zero over its taper.
5. **Roundabouts.** Options: a ring of ordinary one-way lanes between small junctions, one per arm, marked with the
   roundabout they belong to so the rules can read it (priority to the ring, signalling on exit, no stopping, lane
   choice); one junction holding a path from every entry to every exit; a roundabout described by a few numbers
   (centre, radii, lanes, arms) that the build tool expands into the ring of lanes. Provisional, as the research
   assesses them: described by numbers, expanded into the ring of lanes; turbo roundabouts and ovals get templates of
   their own; a mini-roundabout stays one small junction with paths around a painted centre. The ring needs the walk
   ahead bounded first (it has no proven bound where lanes part and meet again, and a ring does exactly that).
6. **New lane kinds, areas and zones.** Cycle lane, bus lane with hours, tram track, car-park aisle, hard shoulder;
   square, shared space, pedestrian zone, home zone, school zone, car park, verge, water, park. What each kind means for
   the rules (who may drive there, when, how fast) is a country's data, not code (D-0163).
6b. **Car parks.** Options (no source describes how lane-level maps draw car-park ramps, so these are untested
   proposals): each deck a level, aisles as lanes, bays beside them, ramps as lanes that change level; decks as areas
   where the car may drive freely, which parking practice needs, with bays as polygons; a car park as a small network of
   its own joined to the streets at its entrances, placed many times. Provisional: decks as levels with aisles as lanes,
   and decks as free areas where the practice needs free manoeuvring; the self-contained car park later, if there are
   many.
7. **Borders and solid things** (the owner's words of 18:24Z to 18:28Z; the facts and figures are in
   `research_notes/city-design/borders.md`).
   - *Today, read in the code.* The physics holds the flat ground (`world.rs:8-33`), the traffic's boxes
     (`traffic.rs:277`, `:1026`), the training ground's cones and parked cars (`exercise.rs:250-275`) and the car's
     body, one box (`vehicle/mod.rs:97-106`). Each wheel finds the ground with one ray down from above its centre,
     through Rapier's ray-cast vehicle (version 0.36.1), and has no shape of its own (`vehicle/mod.rs:108-119`); the
     rays hit everything but the car's body (`:326-335`). A kerb is only the side of a lane, with no kind or height
     (`road-network/src/lib.rs:57-64`). The game draws pavements 0.12 m high (`streets.gd:20`) and places box
     buildings in its own drawing code (`streets.gd:301-343`); the physics has neither. So the car meets other
     vehicles, cones and parked cars as solid, and drives through buildings, posts and kerbs.
   - *Borders as data.* Each edge of a lane or an area names its border: a kind (flush, mountable, full kerb, bus kerb,
     island kerb, overrun apron, wheel stop, verge, drop-off, ditch, guard rail, concrete barrier, parapet, wall,
     bollards), a height, a face (upright, sloped or rounded), a width, and the length of its transitions (a dropped
     kerb's ramps). The values are the country's data, each with its source (rule 8). The research's bands: flush 0 to
     30 mm at crossings and driveways (UK 6 mm, Japan 2 cm, Germany 2 to 3 cm); mountable 30 to 80 mm (Germany's
     rounded kerb 6 to 8 cm); full kerbs 100 to 150 mm (UK 100 to 125 mm, Germany 12 to 14 cm, the Netherlands 12 cm),
     152 to 203 mm in the US and up to 25 cm in Japan; bus kerbs 125 to 140 mm, special ones up to 220 mm; barriers,
     parapets and bollards 0.75 to 1.8 m.
   - *The ground and the solid things.* Pavements, blocks, islands and verges become raised ground at their border's
     height; barriers, walls, posts, signs, signals, buildings and trees become fixed shapes. Both are built from the
     city's pack in a fixed order when the world is made, as the ground is today, so every run makes the same world
     (rule 4). Buildings come from the city's data, not from the drawing, so what is drawn and what is solid agree.
   - *The wheel.* The research calculates, without running it, that today's ray wheel climbs a 12 cm kerb at once at
     any speed, feels it about 0.25 m late, and has nothing that stops the tyre's side against the kerb's face; at 60
     steps a second it also misses raised strips narrower than 0.23 m at 50 km/h. Options for the design: W1, keep the
     ray (cheap, wrong above about 5 cm); W2, sweep the wheel's shape along its travel, as PhysX and CARLA can
     (Rapier's controller has no such sweep, so the game's own code would cast it: four casts a step, for the
     player's car only); W3, W2 plus a contact that lets a kerb's face push back on the tyre, so a wheel stops against
     a kerb at walking pace and mounts it only with speed. Provisional choice: W3, because the UK, Polish, Californian
     and Japanese tests judge touching and mounting the kerb; its cost and its sameness across runs are measured in
     the design. The traffic's vehicles stay boxes: they never mount kerbs.
   - *The body.* A flat box from 0.15 m above the road; the research calculates that its nose dips to about 0.07 m
     under hard braking, so a 15 cm kerb would strike it: right for a real bumper, coarse in shape. The vehicles
     design's shapes (SPEC-sim-vehicles, `[[shape]]`) can refine it.
   - *Judged.* The parking goal's "Touched the kerb" grows to every kerb. New: "Mounted the pavement" (the UK marking
     sheet, Poland's exam, California's "strikes object", Japan's points by how far the wheel went); "Hit an object"
     (red, and the preset ends the drive, as for a vehicle); entering a hatched or excluded area; parking before a
     dropped kerb, or on a footway where the country forbids it. Each rule and its values are the country's data.
   - *Damage* (a burst tyre after a hard kerb strike, a bent wheel) stays the owner's open decision, listed under
     T-2116. The research found little: one tyre patent whose tyres punctured at 20 to 30 km/h on 90 to 110 mm kerbs
     struck at 30 degrees.
   - *Cost and records.* A district holds a few thousand fixed shapes; their cost per step is measured in the design,
     and only the player's four wheels sweep. The 27 recorded drives of rule 6 keep their paths and faults; a drive
     the new ground would change (`district-kerb`, section 6) keeps a world without it, or waits for a decision
     that bends the rule.
8. **Trees and sight lines.** Two kinds in the data: trees and hedges that a situation relies on to hide a junction or a
   bend are part of the situation and always drawn; background trees may be thinned by a drawing setting. Nothing the
   simulation judges reads visibility today; if a later judgment does, it reads the city's data, never what a device drew.
9. **Authoring the city.** Options: extend today's description and generator (our own text format, templates for
   roundabouts, interchanges and car parks); author in the open map's data format in its free editor from an empty
   file and convert (the earlier research's recommendation, which also serves real districts later); a road tool inside
   the game engine's editor; or a mix of templates and hand drawing. To be settled in the design task, with the second
   model's review (a technical design decision).

### Railroads, across the tiers (the owner's reminder of 16:42Z)

A railway touches four tiers, so it is planned as one thread through them:

- **Tier 1 (on the flat):** a level crossing's markings, signs and rails across the road; tram tracks in the street; the
  crossing's lights and barriers as a signal the network holds, at first on a fixed plan like a traffic light.
- **Tier 2 (heights):** a road rising over the railway on a ramp; a humped crossing.
- **Tier 3 (roads over roads):** a railway bridge over a street with a height limit; a road bridge over the tracks; an
  underpass.
- **Tier 4 (road users):** trains that run to a timetable on the simulation's fixed clock, part of the state like the
  traffic, so a replay shows the same train at the same tick; the crossing's lights start a set time before a train
  and the barriers follow; trams that run on street tracks and stop at stops; the faults that need them (entering
  when the lights flash, stopping on the tracks, a queue across the crossing, passing a tram at a stop where a
  country forbids it).

### People and animals, across the city (the owner's words of 16:44Z)

They are road users of tier 4. People on foot already have a design task, T-2109 ("People on foot and the faults that
need another road user", SPEC-sim-road-users); the kinds below and the animals are a design of their own, T-2239,
which builds on it.
The owner named cats and dogs, birds and human crowds, and people who are old and slow, normal, disabled, fast and less
predictable kids, and drunk; everything else in the lists below is my expansion of those words, not yet reviewed.

**Kinds of people, each a behaviour profile in data** (walking speed, how they choose a gap, how predictable their
path is, how visible they are, where and when they appear):

- adults walking at a normal pace; people in a hurry who cross between cars; joggers who use the road's edge;
- old people who walk slowly, take longer to cross and may misjudge a gap;
- people with disabilities: wheelchair users (slower, low and so harder to see, need dropped kerbs), blind people with
  a white cane or a guide dog (they may not see the car; the rules give them priority), people who cannot hear the car;
- children: small, so hidden by parked cars; fast; change direction without warning; run after a ball; come out of
  schools, parks and playgrounds in groups at set times;
- teenagers looking at a phone who step out without looking; parents with a pram that goes into the road first;
- drunk people at night near bars, who stagger and cross anywhere;
- people opening a parked car's door, getting out of a taxi or a bus, delivery workers crossing to a van, workers in
  road works;
- crowds: a school's exit, a station when a train arrives (from the railway's timetable), a market square, a tram stop,
  the end of a match or a concert; in a crowd, when one person starts to cross on red, others follow.

**Animals**, each with its own kind of surprise:

- cats that dart across, at night first seen as two lit eyes; dogs on a lead beside their owner, and loose dogs that
  run into the road;
- birds: pigeons on the road that fly up as the car comes; ducks or geese crossing slowly near the river;
- in the countryside: deer and wild boar at dusk and dawn where warning signs stand, cows or sheep on a rural road,
  horse riders.

**Where they appear** is part of the city's design: each place has its population and its hours (children at the
school at its times, crowds at the station at train times, drunk people in the bar street at night, dogs and joggers in
the park, deer in the forest at dusk, ducks by the river). The coverage matrix gets rows for each such hazard, matched
to the hazard kinds of the hazard-perception tests.

**The rules they keep** are the traffic's: they are simulation state on the fixed clock (rule 18); "random" means drawn
from the drive's seed, so a replay shows the same cat at the same tick (rule 19); one step for all (rule 20); how many
of them a device draws may be relaxed, never who is there (rules 7 and 24). How often each kind appears is a setting of
the drive, on a screen of its own (the owner's "a screen and a setting for everything"), recorded with the drive, and
locked to fixed values in a scored drive.

**What the game judges with them** (T-2109's faults, and those T-2239 adds): giving way to people on a crossing and to people
crossing where the car turns; speed where children are; room when passing; a contact with a person or an animal; and,
for animals, the right response: braking under control for a small animal rather than swerving into danger, and a firm
stop for a large one.

## 4. Districts and exam routes (named by what they cover)

Draft districts, each a theme a learner can recognise (look, building height, street width), with a landmark at each
major junction and no dead ends except places made for turning (the earlier research's guidance). Not sized: the
development plan sizes the city after one district is drawn and timed (experiment 8).

An invented river-valley city: an old town on a hill, a flat centre on the river terrace, residential slopes, an
industrial district along the railway and the port, an expressway ring, and countryside around. The figures in
brackets are ranges from `research_notes/city-design/geometry.md` with their source there; each value the city ships carries its
source, licence, date and grade (rule 8). Figures marked as a design choice are mine, not the research's.

1. **Old Town on Castle Hill.** Landmark: the castle and the church tower. Narrow streets (lanes 2.5 to 3.0 m;
   single-lane working between bollards 2.75 to 3.5 m), cobbles, steep streets (up to 10 to 12 %, one street of about
   15 % for hill starts, a design choice above the Polish limit of 10 to 12 % for new streets; real streets reach 28 to
   35 %), a one-way loop, a market square with circulation, bays,
   pigeons and crowds on market days, a pedestrian zone with delivery hours, a mini-roundabout (up to 28 m across in the UK, 13 to
   22 m in Germany), corners with poor visibility, a narrow gate where oncoming traffic gives way, parking on a hill,
   a staggered junction, the bar street (drunk people at night), old people near the church, tourist crowds, cats.
2. **The Centre on the river terrace.** Landmark: the station and the town hall square. Avenues of two and three lanes
   each way (3.0 to 3.5 m), signalled junctions with turn pockets and filter arrows, a box junction, bus lanes with
   hours, bus stops at the kerb and in lay-bys, tram tracks in the middle of the road with stops with and without
   islands, a large circular square (a multi-lane roundabout with spiral markings, 60 to 100 m across, a design choice within the UK's 28 to 100 m for normal roundabouts), a signalled
   roundabout, a one-way grid with contraflow cycle lanes, protected cycle tracks behind bollards, advanced stop lines, a multi-storey
   car park (split-level decks, ramps of 1:6 to 1:10 with transitions, 2.1 m headroom, bays 2.4 by 4.8 m, 6.0 m aisles
   at 90 degrees, pillars with guards, wheel stops), an underground car park under the square (ramps up to 15 % with a flatter 3 m before the street, a
   spiral ramp of at least 5 m inner radius, a barrier with a ticket machine), the station with its taxi rank, drop-off
   and bus interchange and its crowds at train times, loading and disabled bays, a low railway bridge over a street
   with a height limit below the rigid truck's 3.60 m (a design choice), zebras and signalled crossings, a junction where U-turns are allowed and no-U-turn signs at the
   others, a hospital with an ambulance entrance, a shared-space street beside the town hall square.
3. **The River and its bridges.** A main bridge of two lanes each way with parapets, a narrow old bridge where one side gives way, a
   railway bridge over the riverside road, an embankment road with bends, an underpass under the main bridge, a tunnel
   under Castle Hill (lights on, no overtaking, at most 5 % gradient for a new tunnel by the EU rule, an emergency
   lay-by), quays with angled parking (45 and 60 degrees), ducks and geese crossing, joggers, cyclists from the
   riverside path, a stadium on the bank (crowds at a match's end, an officer directing traffic at its junction).
4. **The Residential slopes.** 30 km/h zones, home zones at walking pace, humps, speed cushions, chicanes, pinch points,
   raised tables and gateways, equal crossroads with the country's default priority, T-junctions, cul-de-sacs with turning heads
   (turning in the road), cars parked on both sides (waiting in gaps), a school with its time-limited zone, a zebra with
   a crossing patrol and children at set times, a park and a playground (children, dogs, cats), driveways with cars
   reversing out, small single-lane roundabouts (26 to 40 m across), cycle streets, slopes up to 8 to 10 %, a care home
   (old people crossing slowly), a supermarket's car park, hedges and garden walls at corners, a school-bus stop where the country has school buses.
5. **The Industrial district, the port and the railway.** Wide roads with trucks, loading areas, level crossings of
   every kind (full barriers, half barriers, lights only, an open crossing with a cross sign, one where a junction just
   beyond makes traffic queue across the tracks), sidings across roads, the freight yard, the port's gate with a barrier, a petrol
   station, a bus depot, road works that move by the drive's seed (a lane closed, temporary lights, a contraflow), a road bridge over the tracks on
   ramps and an underpass under them.
6. **The Expressway ring.** Two lanes each way (3.5 to 3.75 m) with crash barriers, grade-separated junctions (a diamond, a partial
   cloverleaf, a roundabout over the road), slip roads with acceleration and deceleration lanes, a lane drop, a stretch
   in a tunnel, emergency areas, a hard shoulder with a stretch where signs open it as a running lane, a ramp meter
   on one slip road (US), signs over the lanes, a service area with fuel and parking, the emergency corridor
   when an ambulance comes, a turbo roundabout where the ring meets the industrial district.
7. **The Countryside.** Rural roads (7.3 m) with bends, crests and overtaking stretches, a hill road with hairpins and a
   long descent (6 to 8 %), a single-track lane with passing places, a village with a gateway, calming and a Y-junction, a level
   crossing without barriers, a forest road (deer and boar at dusk, warning signs), farm entrances and tractors, cows or
   sheep crossing, horse riders, a narrow bridge with priority, a causeway over a lake with guard rails, open to crosswind.
   Its edges: soft verges and gravel, an edge drop-off, a ditch, rumble strips, and marker posts every 50 m (DE).
8. **The Retail park, the test centre and the manoeuvre ground.** A large surface car park (bays forwards and in
   reverse, angled bays, parallel bays, disabled and charging bays, wheel stops, trolleys, people walking), an arterial
   with a two-way centre turn lane (US), a drive-through and a car wash, the test centre where exam routes start and
   end, with marker posts on its streets for stopping at a set point, and the manoeuvre ground: a lane driven forwards
   and in reverse, a hill-start stand of 2.5 to 5.5 degrees with at most 0.2 m of roll-back (Poland's 2023 exam
   regulation), the bays of today's exercises, an emergency-stop straight, and Japan's closed course: a circuit with a
   straight and curves, the S-curve and the crank, a recess to reverse into, a parking box, junctions with and without
   a view (hedges, walls), a signalled junction with its crossing and stop line, a designated stop with its sign and
   line, an obstacle to pass, and a level crossing with its white line.

**Exam routes**, each an ordered itinerary through named places with the matrix rows it passes. Proving that a route
really passes each place, in its direction and between its start and end, is the coverage check's work (section 5).

- A, a city test, from the test centre and back: the arterial's centre turn lane (B5); in the Residential slopes a
  30 km/h gateway (F5), humps and a chicane (F1), an unsigned crossroads behind hedges (B2, G5), the school at its
  hours with its patrol (E3), a zebra (E1) and a street parked on both sides (C7, C8); in the Centre lane changes on an
  avenue (C2), a signalled junction with a filter arrow (B4), the box junction (B13), the tram's tracks and a stop
  (E5), the bus lane (C13, E6) and the circular square (B11); a parallel park on a Centre street (A8); a stop at a
  marked point at the test centre (A6).
- B, following signs, from the test centre by direction signs alone (G1): to the station (signalled junctions B4, the
  one-way grid C1, the station's drop-off and its crowds E10), then to the Old Town (the market square F4, the
  mini-roundabout B10, a narrow street C7); one reversing manoeuvre in the Residential slopes (A14 or A15) and, on
  some seeds, an emergency stop on a quiet street there (A7).
- C, out of town: on the Expressway ring, joining (C3), lane changes and the lane drop (C2), the hard shoulder's
  stretch (H8), a grade-separated junction (D6) and leaving (C3); in the Countryside, bends and crests (C5, A5), an
  overtaking stretch (C6), a tractor (E14), the rural edges (H4), the village gateway and its calming (C4, F1) and the
  level crossing without barriers (E7); back by the ring.
- D, hills: in the Old Town, a hill start on the steep street (A3) and parking on a hill (D1), the narrow gate (C7),
  the mini-roundabout (B10) and the staggered junction (B7); the tunnel under Castle Hill (D2); by the River, the
  narrow old bridge (D4) and the embankment's bends (C5).
- E, railway and industry: in the Industrial district each kind of level crossing, the one with a junction just
  beyond included (E7), trucks turning wide (E14), the road works the seed sets (C9), the underpass and the road over
  the tracks (D9) and the port's gate (G7); in the Centre, the low railway bridge, driven in a van or a truck (D5).
- F, at night (with the weather and time-of-day design, T-2158): the Old Town's bar street (E9), the tunnel (D2), the
  unlit rural roads and the forest road with its animals (G2, E11).

### A second layout against memorising

A learner who drives one city long enough learns its routes by heart. The research found CARLA's two large towns built
as a pair for exactly this reason: train on one, test on the other. Two answers, not exclusive: exam routes drawn from
many, chosen by the drive's seed; and, once the first city stands, a second layout built from the same kits
(roundabouts, interchanges, car parks) as a later task.

## 5. The coverage check

A file beside the city's description lists, for every situation of the catalogue, the places that hold it (a junction,
a lane, a car park), the routes that pass it and the evidence for each judgment it needs. A test reads the city's
network, that file, the catalogue and a country's data, and reports each situation at three levels:

- **Placed**: each named place exists and has the features the situation needs, checked by a predicate for each kind
  of place: a hill start's lane rises by the grade the country's data names, a signalled crossing has its signal, a
  level crossing has its barriers or its lights. A reference alone proves nothing, so a flat lane labelled as a hill
  fails. A kind of place with no predicate yet is reported as unchecked, never as placed.
- **Drivable**: a route passes the place in its direction and between its start and its end. A situation that needs
  another road user also names the conditions under which the drive meets one (a train at the crossing, a person on
  the zebra), drawn from the drive's seed.
- **Judged**: for each judgment the situation needs, a recorded drive or a test raises that fault at a place of that
  kind, under that country's data and in that mode. A fault's name proves nothing by itself: `kerb_touched` reads
  only a parking goal's kerb today, so it does not judge a street's kerb. Evidence is kept per situation, kind of
  place, country and mode, not per place: one drive past one zebra serves every zebra the predicate passes.

The test fails on a broken reference, a place without its features, a route that claims what it does not pass and
evidence that does not raise its fault. A situation is complete when it is placed, drivable and judged; one that
is not is reported with the levels it lacks. On the first district the report lists what is missing, as T-2114's
third item allows ("or is listed as missing"). On the designed city every situation that applies to the first country
is complete, apart from the sub-cases the catalogue marks deferred or out of scope (T-2233's second item); T-2116's "A
full mock exam works across the city" asks the same.

The check's own tests hold the negative cases:

- a flat lane labelled as a hill;
- a crossing without its claimed control;
- a route passing the wrong way or outside its interval;
- an encounter that cannot happen under the chosen conditions;
- a fault named whose detector cannot judge the claimed place.

The catalogue's tests check that each country's qualification survives, such as the UK's "where possible" on A3 and
the EU's "if possible" on G1. G6 (vehicle checks, eco-driving, assistance) is not a place: the report lists it apart,
for the mode and vehicle work.

The catalogue keeps, per country, the source, whether the test or only training names it, the licence class, its
conditions and the version in force, and it selects a country's situations by those. It names situations and their
sources and holds no country rule: a threshold (a grade, a distance, a width) stays in the country's data (rule 1).
The numbers in `city-coverage.md` are then derived from it, not kept by hand.

**Where it lives (proposed for T-2235).** In a module of the host crate, `crates/sim-server/src/coverage.rs`. That
crate already reads the road network's types through sim-core (`crates/sim-server/src/scenario.rs:144`) and runs the
recorded drives, so no module depends upward. Its contract:

- **Owns:** reading the catalogue (`data/coverage/situations.toml`) and a world's coverage file
  (`data/worlds/district.coverage.toml` beside `data/worlds/district.toml`), the predicate for each kind of place, and
  the report.
- **Exposes:** one function from a world, a country's data and the catalogue to the report. `sim-headless` prints it,
  and `crates/sim-server/tests/coverage.rs` runs it with the negative cases.
- **Depends on:** the road network's types and routes and the rules' profile, through sim-core, and the scenario
  module for the drives named as evidence.
- **Must never know:** a country by name (rule 1), the game, or what a device draws.
- **Kind of code:** production code of the host's tools, as `sim-headless` is; the game does not call it.
- **Its page:** `docs/driving-simulator/sim-world/coverage.md`, linked from the road network's page.

## 6. The notes (provisional)

- **Performance.** The map's grid grows with the city's bounding area, not with its levels (one grid, every level in
  its cells); a 3 by 3 km city is about 140,000 cells of 8 m. The walk ahead must be bounded before rings and slip roads.
  Physics surfaces and solid objects are held near the player's car only, chosen by the car's position alone, so the
  choice is the same on every device. Drawing streams tiles, instances trees, culls what tunnels and floors hide, and
  bakes light, within the 200-dollar phone. City scale also grows the map's grid, its whole-area scans and the walk's
  branching: representative networks and the weakest supported device are measured before any figure is claimed
  (rule 12). The research's likely recipe, to be measured on a real device (no published frame times for that class
  of phone were found): static ground and road meshes in chunks, keeping draw calls in the
  low hundreds; trees as one instanced mesh per chunk with visibility ranges; baked light maps; box occluders for
  tunnels, car parks and dense blocks; the engine's compatibility renderer on the weakest devices. The traffic at city size is an open question of its own: rule 24 simulates
  the whole network, the development plan's assumption A6 simulates vehicles exactly only near the player; the two must
  be reconciled before the city (not in this plan's scope; named as a risk).
- **Who can reach it.** A city is a file on the player's device, read through the same checks that refuse a damaged or
  inconsistent pack. It holds no personal data. Downloading cities, signing them and their licences are not planned yet: T-2111
  designs what a city's pack holds and how it is checked, not how one is delivered.
- **Boundaries.** The road network keeps owning the network's types, its check, the pack, the map and the lights; heights,
  levels, widths, lane kinds and areas are its. The city's build tool is one maker of networks, as the district
  generator is: anything that writes a network passing the check will do. The simulation's ground becomes a supplier of
  surfaces read from the pack (one plane today). The fault engine and the traffic read the network through the map, as
  today. The game draws what the pack and the simulation say.
  The coverage check is a module of the host crate (section 5): it reads the network, the routes, the country's data
  and the recorded drives, and nothing below it depends on it.
- **Recorded drives and randomness.** Rule 6 keeps the 27 recorded drives of its baseline
  (`project/reviews/T-2151/baseline/`) on the same path with the same faults, and only a decision may bend a rule (the
  system model: a change that would bend one is a design change). New behaviour is shown by new recorded drives. One
  of the 27 is expected to change: `district-kerb` drives with the car's right side over the kerb and raises only
  `left_carriageway` (`data/scenarios/district-kerb.toml`). Raised kerbs (T-2242) move its path, and "touched the
  kerb" on every kerb (T-2243) adds a fault. The task that meets it keeps a world without them for that drive, or
  raises the decision before its baseline changes, with the changed drive's reason and its reviewed difference as the
  evidence. Hours, crowds, trains, animals and road works come from the drive's recorded settings, its seed and the
  simulation's ticks by keyed draws (rules 3, 4 and 19), never from the wall clock, a shared stream or a device
  setting (rule 7). What the physics holds near the car is built in a fixed order, and replay tests prove each.
  The baseline's helper counts a drive it does not hold as a difference (`baseline.py`, compare), so new drives go
  into a table of their own, as `project/reviews/T-2151/baseline/added-T-2202/` keeps T-2202's, and the 27's
  baseline is never regenerated.
- **Sources.** The research's ranges mix countries, conditions, old guidance and secondary snippets. Each shipped value
  keeps its source, licence, date and grade (rule 8), and a judgment is presented as a country's rule only from a
  primary source.
- **The pack's new version.** When the road model's types change, the pack's version goes up (rule 5). Its tests: a
  malformed reference refused (rule 15), an old pack refused, a replay of a changed world refused, and answers that do
  not depend on how lines are cut or on the description's order (rules 13 and 16).
- **The player's screen.** A "practise a situation" choice in the menu falls out of the matrix (each row names its
  places); the map view shows them; the camera keeps under tunnel roofs and car-park ceilings; signs of the new kinds
  are drawn; a drawing setting may thin background trees, never the trees a situation relies on.

## 7. What is filed (2026-12-08, 20:56Z)

Under one parent, [T-2233](http://127.0.0.1:4400/t/T-2233), under the game's root, with no milestone, so nothing joins
the first slice or changes its tasks' obligations:

- T-2234, the road model's design (heights, levels, curves, widths, lane kinds, areas, borders, solid things,
  roundabouts: SPEC-sim-roads);
- T-2235, the situations as data, with the check that T-2114's third item now points to;
- T-2236, a proven bound on the walk ahead (needed before roundabouts and slip roads);
- T-2237, lane widths per street in the generator;
- T-2238, slopes in the vehicle model, after T-2234;
- T-2239, kinds of people and animals, after the people-on-foot design T-2109;
- T-2240, the city's look on the weakest supported device, after T-2113;
- for borders and collisions: T-2241, how a wheel meets a kerb (a design); T-2242, raised pavements and street kerbs
  the wheels feel, after T-2241; T-2243, the kerb judgments, after T-2242; T-2244, buildings, posts, signs, signals,
  barriers and trees made solid, with a new fault.

T-2185 (cones and the exercise's kerb), T-2109 and T-2116 keep their scope and milestone; each has a comment pointing
here. Not filed, waiting: cyclists, buses, trams and trains (question 2); naming the districts and routes in T-2116
(the review of this plan). The order of these tasks against the vehicles queue is question 4.

After the second model's first and second reviews (2026-12-09), five of them were amended:
- T-2233's second item asks the designed city to hold every situation that applies to the first country at all three
  levels, and the first district's report to list what it misses.
- T-2235 keeps each country's qualifications, counts a situation judged only from evidence, and names its module.
- T-2242, T-2243 and T-2244 keep rule 6's recorded drives unchanged unless a decision bends the rule.
- T-2243 also tests the allowed cases beside the faults.

## 8. Questions for the owner

1. "Our city": is that a yes to the open decision D-0165 (our own designed city first, real districts later)? This plan
   assumes it but records nothing until you say so.
2. Cyclists and trams: the development plan has them out of the first release. Do cycle lanes and tram tracks come as
   markings and rules only (no cyclists riding, no trams running), or as road users that move?
3. The first country (D-0164) decides which rows come first. For example, the UK's test names the pull-up on the right
   and the angle start; Poland's names equal junctions, trams and interchanges, and its road law names turbo
   roundabouts; Japan's names the S-curve and the crank. The matrix's "asked by" column gives each row's countries.
4. Which track leads: the ground (curves and roundabouts, then hills, then bridges, tunnels and car parks) or the road
   users (people on foot and animals, then cyclists, buses, trams and trains)? My recommendation: kerbs the wheels feel
   and a solid world first (what you noticed), beside the people-on-foot design; then the road model's design
   (section 2).
5. Damage after a crash or a hard kerb strike: none (the drive ends, as today), drawn only, or felt in the car (a
   burst tyre, a bent wheel)? Listed under T-2116 as a decision due before the city.
