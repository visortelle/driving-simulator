# Representing what a flat road network cannot: heights, levels, curves, widths, roundabouts, terrain, car parks

Research for the driving-practice game's own road model. Every page in the source list was read on 2026-12-08.

How to read the markers:

- **[Sn]** is a numbered source in the list at the end. The fact was read on that page on 2026-12-08, either
  through the fetch tool's rendering of the page or on PDF pages seen directly.
- **(search snippet only)**: the fact was seen only in a search engine's summary. The page was not opened, or it
  failed to load.
- **(from background knowledge, not read)**: the fact was not read anywhere in this session.
- **Analysis:** marks my own reasoning, which is not a sourced fact.

Coordinates: the game's plan point is (x, z) in metres. Height is written h below; it is Godot's y axis, which
points up.

## In short

Maps built for perception and traffic simulation (Lanelet2, SUMO) put a height on every polyline point and treat
the network as mostly flat. Formats built for road design (OpenDRIVE, RoadRunner) keep the plan line
two-dimensional and add a height profile over distance along the road, plus a cross slope: an angle in OpenDRIVE, a
percentage in design practice. Roads crossing at different levels share no node or junction. A vehicle is placed on
its level by an identity it carries (SUMO), by a 3D nearest search (CARLA, Autoware), or by an integer layer (OSM,
Waze, Lanelet2's 2.5D convention). Under the game's constraints, the strongest fit is:

- curves sampled into polylines offline, with stations stored;
- height and width as profiles over station, with their own breakpoints;
- cross slope as a ratio, or none;
- an integer level on lanes and grid entries;
- vehicles that carry their lane and level.

The gaps: no numbers for a low-end phone, no source on car-park ramps, and city-builder internals unread.

## The constraints as this file uses them

- **C1, flat today.** Points are (x, z). A lane is a polyline centre line with one width. Junction paths are
  cubic Bézier arcs. A point is matched to a lane through a grid of 8 m cells.
- **C2, plain arithmetic at run time** (add, subtract, multiply, divide, square root, compare). The build tool
  may use any maths. Analysis: the rule bites in four places.
  - Angles: superelevation, and headings stored as angles.
  - Distance along a circular arc: it needs an angle.
  - Spirals: they need Fresnel integrals.
  - Anything iterative (closest point on a Bézier, Bézier arc length): it counts as plain arithmetic only with a
    fixed number of steps.

  A built file that every device reads is bit-identical by construction, whatever maths produced it. That holds as
  long as it is stored in binary, or in a text form that every device parses to the same bits. Analysis.
- **C3, independence from how a centre line is cut.** Analysis: there are two readings, and they behave
  differently.
  - (a) *Shape independence*: the road it describes (its geometry, heights and widths) does not change when a line
    is split or resampled.
  - (b) *Bit independence*: the bits of every answer stay the same.

  Reading (b) cannot be reached in floating point for any geometric projection: summing segment lengths, or
  projecting onto two halves instead of one whole, rounds differently. It can be reached for quantities that do not
  depend on the cut (profiles over distance, terrain grids, level ids), if distance along the line comes from values
  the build tool stored. This file assumes reading (a) plus "answers equal within rounding". It says which options
  break (a).
- **C4.** The weakest target is a phone of about 200 US dollars. The visual style is simple geometry with good
  lighting.
- **C5.** Shipped code must be under MIT, BSD, Apache-2.0 or Zlib. The city starts from an empty file and
  contains no real map data.

---

## 1. Heights along a lane

### How the formats and engines do it

- **OpenDRIVE** keeps elevation on the road's reference line, not on lanes [S1].
  - The elevation profile is a list of elements. Each is a cubic in ds, the distance from that element's own start,
    and holds until the next element. The default is 0. No continuity rule (matching value or slope where elements
    join) was found on the page.
  - *Lane height* (inner and outer offsets) exists only for small features such as kerbs and raised walkways. It
    must not be used to express road elevation [S4].
  - Inside a junction, version 1.8 adds a *junction elevation grid* [S9]. It is a coarse square grid of heights that
    overrides the connecting roads' own elevations inside the junction boundary. Heights inside it are interpolated
    bicubically, and cubic transitions blend it into the incoming roads. Its stated purpose is to remove height
    mismatches and gaps between connecting roads.
- **RoadRunner** offers two kinds of vertical road curve [S50]. A *quadratic* curve interpolates height between
  nodes, with a blend range. A *cubic* curve interpolates height and slope. Its clothoid-fit helper also fits a cubic
  vertical curve. Per its bridge tutorial (search snippet only), two crossing roads become an intersection by
  default; an overpass is made by dragging that road's height profile up in a separate 2D editor.
- **Road design practice** (search snippet only) builds the vertical alignment from straight grades joined by
  equal-tangent parabolas: height = h0 + g1·x + (g2 − g1)·x²/(2L), where x is horizontal distance. That needs only
  additions and multiplications.
- **Lanelet2** gives every point a 3D coordinate, and line strings interpolate linearly between points [S15, S17].
  - The guide says z matters less because roads are mostly flat, but matters where roads overlap [S15].
  - The paper says height is needed for a road's height profile and "to prevent a crossing bridge from being
    misinterpreted as an intersection" [S17].
- **SUMO** lets every shape point carry a z (x,y,z); nodes carry a separate z [S19, S20, S21, S23].
  - z can come from the input file, from a GeoTIFF or shapefile heightmap, or from OSM `layer` tags.
  - With layer tags, each layer is raised by a chosen number of metres. The reconstruction keeps grades under a
    threshold, by default 10 % at 50 km/h, scaled with road speed.
  - netconvert warns about grades above 10 % and smooths them by default. `flatten` removes all z.
  - A 2023 list reply blamed an implausible slope on bad input elevation (4 m of drop in under 10 m) and suggested
    smoothing the heightmap [S26].
  - Only some models use the slope: an electric-vehicle model, an emission model and one car-following variant
    [S19].
- **CARLA** reads heights from its OpenDRIVE file. The segments in its nearest-waypoint index have end points that
  include elevation [S46].
- **Games and engines:**
  - Cities: Skylines II segments hold cubic Bézier curves with 3D control points for their left and right edges,
    and nodes carry an elevation value (search snippet only; the modding pages loaded nothing past their sidebar).
  - Godot's own Curve3D is a 3D Bézier, baked into points 0.2 m apart by default. Its sampling and closest-point
    helpers work on that baked polyline [S71].
- **OSM** has no height on a way [S51, S55]. `incline` gives a grade, preferably in percent, with the sign following
  the way's direction and the steepest practical value recorded. `layer` is explicitly not a height.
- **Galin et al. 2010** turn a generated road into "a set of piecewise clothoid splines representing the trajectory
  of the road" [S80]. They then sample it uniformly into a polyline, and label each sample road, tunnel or bridge by
  its height above or below the terrain.

### Options for the game

**H1. A height on every centre-line vertex, linear between vertices** (Lanelet2, SUMO).

- At run time: h = h_a + t·(h_b − h_a). Plain arithmetic.
- C3: breaks reading (a) unless the build tool gives every inserted vertex an interpolated height. Grade breaks can
  sit only on plan vertices, and resampling a curve more densely forces a new list of heights.
- Pros:
  - The smallest change: the polyline gains a third coordinate.
  - One data structure serves both meshes and simulation.
  - Shared end points make joins at junctions continuous for free.
- Cons:
  - Grade is constant within each segment, so a crest or a sag becomes a chain of kinks.
  - Smoothness needs many vertices.
  - Profile edits and plan edits are entangled.
  - The grade a vehicle feels (for uphill force) jumps at every vertex.

**H2. A separate profile over distance along the line, with its own breakpoints** (OpenDRIVE, RoadRunner, road
design). The plan line stays (x, z).

- Form: straight grades joined by parabolic vertical curves, or piecewise cubic Hermite pieces that set height and
  grade at each breakpoint. The build tool writes the distance along the line ("station") at every vertex.
- At run time: find the profile piece by comparison, then evaluate a quadratic or cubic in ds. Plain arithmetic.
  Grade is the derivative, one more multiply-add.
- C3: reading (a) holds exactly, because cutting the plan polyline never touches the profile. Answers are equal
  within rounding when a query's station is the stored vertex station plus the part inside the segment.
- Pros:
  - Smooth crests and sags from a handful of numbers.
  - Grade comes analytically, for vehicle physics and for rules such as hill starts.
  - Plan and profile are edited separately, as RoadRunner does.
  - It has the same form as the vertical alignment in road design practice (search snippet only).
- Cons:
  - Two parametrisations to keep consistent.
  - Profiles kept per lane can disagree with a neighbour and leave a step between lanes. Lanes of one carriageway
    should take their profile from one shared line (OpenDRIVE's choice), and today's lane-only model has no such line.
  - Meshes must sample the profile.

**H3. Ground from a terrain heightmap, with profiles only where the road leaves the ground.**

- At run time: bilinear interpolation of four grid heights. Plain arithmetic, and independent of the cut.
- Pros:
  - One height source for road and off-road.
  - Cheap.
  - Terrain edits carry the roads with them.
- Cons:
  - A heightmap has one height per cell, so it cannot carry stacked levels. Bridges, tunnels, ramps and car-park
    decks still need H1 or H2.
  - Roads inherit the terrain's roughness unless the build tool flattens a corridor first, as Godot Road Generator
    does with Terrain3D [S65].
  - Analysis: the rendered terrain's triangles must match the simulation's interpolation, or wheels float or sink
    by centimetres.

**H4. 3D cubic Béziers per piece** (as in Cities: Skylines II; the game's junction paths are already cubic Béziers).

- At run time: a position at a given parameter is plain arithmetic. Distance along the curve and the closest point
  need fixed-step tables or fixed-iteration solvers (section 4).
- C3: splitting a Bézier changes its control points, so answers are equal within rounding at best.
- Pros: one curve gives both plan and height, and designers drag handles.
- Cons: height is tied to the curve parameter, not to distance; slope over distance needs the arc-length mapping;
  every query costs what section 4's run-time Béziers cost.

**Junction paths** (analysis). A path joining lanes at different heights needs a height of its own. Three ways to
give it one:

- a cubic Hermite over the path's own station that matches both lanes' end heights and grades (plain arithmetic);
- sampling the path, with heights, into a polyline at build time;
- one height surface for the whole junction, like OpenDRIVE 1.8's grid [S9], which keeps crossing paths at the same
  height where they cross.

If two paths cross at different heights, they are not one junction but two levels (section 3).

**Assessment** (analysis): H2 for every lane and junction path, and H3 only for ground off the road. Within today's
model, the cheapest way to keep neighbouring lanes consistent is for the build tool to derive each lane's profile from
a shared carriageway line and write the result per lane.

---

## 2. Cross slope

### How the formats and engines do it

- **OpenDRIVE** describes the cross-section with a *lateral profile* [S1].
  - *Superelevation* is a roll angle in radians around the reference line, a cubic in ds. Positive values fall to
    the right.
  - *Shape* elements give a cubic height across the road (in t), interpolated linearly along the road. Combining
    shape with superelevation is deprecated.
  - Version 1.8 adds a *cross section surface* (polynomials in t), which may be combined with neither.
  - A lane's `level` attribute takes that lane out of superelevation and shape, and every lane further out must
    follow [S1, S4]. A search summary of the page names kerbs, borders and pavements as the typical cases.
- **CARLA**'s OpenDRIVE parser reads lateral profiles but passes only shape entries on to the map. A code comment says
  superelevation and crossfall still lack classes of their own [S47]. In effect they are ignored.
- **RoadRunner** sets banking angles through superelevation nodes; a lateral profile property controls height across
  the road [S50].
- **Road design practice** (search snippet only): normal crown is about 2 % down from the centre on each side. The
  maximum superelevation rate is 4, 6, 8 or 10 %, depending on the state agency and the setting (TxDOT, Iowa DOT,
  WSDOT).
- **Lanelet2** has no cross-slope element. The left and right bounds are separate 3D line strings, so the cross
  slope is whatever their heights say [S15, S17].
- **SUMO**: no cross slope in any page read.

### Options for the game

**X0. No cross slope in the simulation; the crown is drawn in the mesh only.**

- Pros: no cost; each lane's vehicle model stays planar; CARLA effectively does this.
- Cons: no banked curves; a car straddling the crown sits at the centre height.

**X1. Cross slope as a ratio (rise over run) per carriageway side, as a profile over station.**
h(s, t) = h_ref(s) + t·k(s).

- Plain arithmetic, with no tangent at run time. An OpenDRIVE angle converts at build time (k = tan θ).
- Analysis: at a 2 % crown or 6 % superelevation, the difference between an angle and a ratio does not matter.
- Pros: cheap; covers crown, banking and the transitions between them; independent of the cut.
- Cons: needs a reference line per carriageway, as H2 does; does not cover kerbs or gutters.

**X2. Heights on the lane boundaries** (Lanelet2 style). Each boundary polyline carries its own heights, and height
across a lane interpolates linearly with the lateral fraction.

- Pros: no concept beyond H1; works with tapering widths; allows any banking.
- Cons: twice the height data; inherits H1's coupling to vertices; neighbours must share boundaries to avoid steps.

**X3. Full lateral shapes** (OpenDRIVE shapes).

- Pros: kerbs, gutters and crowned junctions.
- Cons: far more than driving practice needs, and costly to evaluate and to author.

**Assessment** (analysis): X0 now, and X1 if banked rural curves or visible crowns come to matter. Kerbs are better
as separate objects; OpenDRIVE also treats them as small-scale lane height rather than as cross slope.

---

## 3. Stacked levels, and locating a vehicle on them

### How the formats and engines keep stacked roads apart

- **OSM** [S51–S54]:
  - `layer` orders features only where they cross. Values run from about −5 to 5, and ways on different layers must
    not share a node at the crossing. A layer says nothing about height, and a negative layer does not mean
    underground [S51].
  - `level` numbers floors in buildings, and may be used on roads inside parking structures [S52].
  - A bridge way is split where it meets solid ground, and usually gets layer 1 [S53]. Tunnels usually get −1 [S54].
- **Waze**: every segment has an elevation, ground by default. Segments that overlap must have different values; this
  tells routing that an overpass does not connect to the road below [S61].
- **HERE**: its z-level pages returned 404 (section 12).
- **Lanelet2** [S15]:
  - It suggests a 2.5D convention in which height stays 0 except where it separates bridges and tunnels.
  - It warns that the routing graph must then not read a one-unit difference as one metre, which would create false
    conflicts between lanes.
  - Routing conflicts are found in 2D or in 3D depending on a participant height passed to queries (search snippet
    only; the ROS pages blocked automated reading).
- **OpenDRIVE** [S8, S11, S12]:
  - Nothing in the pages read forbids two roads from overlapping in plan. Movement from one road to another is
    defined by links and junction connections [S8].
  - Tunnels and bridges are objects that mark a stretch of a road (start, length, type); they carry no geometry of
    their own.
- **SUMO**:
  - Edge shapes may carry z. netconvert's overlap check ignores edges separated vertically by at least a threshold,
    4 m by default [S20].
  - A 2018 list message, about pedestrian crossings, notes that a crossing needs a junction [S27]. It does not say
    how road edges that cross without a junction are treated.
  - A search summary attributes to a maintainer the stronger statement that edges interact only at shared junctions.
    The page holding that statement was not found.
- **RoadRunner** (search snippet only): crossing roads become an intersection unless one height profile is raised.
- **OpenTTD**:
  - It is a tile map with one 8-bit height per tile (search snippet only).
  - A bridge is stored as ramps on its end tiles; the tiles beneath carry only two bits, saying that a bridge passes
    above and along which axis [S62].
  - The page describes tunnel tiles only as entrances and exits, and describes no interior tunnel tiles [S62].
  - A vehicle inside carries a flag meaning it is in a bridge or tunnel [S63].
- **Recast navigation** (search snippet only): its voxel heightfield is split into non-overlapping layers, each a 2D
  grid with a height range per column.
- **Cities: Skylines** (search snippet only, from a summary of the developers' diary): roads come in five variants.
  They are ground, slightly elevated, bridge, slope (from ground to underground) and tunnel.

### How they locate a vehicle

- **Identity carried with the vehicle, or hints.**
  - SUMO's `moveToXY` takes an optional edge and lane, meant to resolve ambiguity where roads overlap, such as
    bridges or overlapping internal edges at junctions [S24].
  - A flag bit restricts the mapping to edges of the vehicle's own route. Heading scores the candidates, and the
    mapping fails beyond 100 m [S24].
  - A 2020 list reply adds that z cannot be set through `moveToXY`. Where roads lie on top of each other, the caller
    should name the target edge [S25].
  - esmini snaps a position either to the closest lane or to an assigned route [S48].
  - OpenTTD vehicles carry their in-bridge or in-tunnel flag [S63].
- **3D nearest.**
  - CARLA queries an R-tree with the location's x, y and z [S46]. The tree is built from lane segments. A curved
    lane is walked in 1 m steps, and a new segment starts when the heading has turned by more than 1.8° or the
    segment would exceed 100 m; a straight lane is one segment. The segment ends include elevation, and distance is
    measured point to segment in 3D.
  - Autoware's `find_nearest` first filters by a 2D box. It then keeps lanelets whose vertical extent lies within
    `z_range` of the pose's z (2.0 m by default), and finally ranks by 2D distance. Its other closest-lanelet helpers
    have no height term [S18].
- **Plane only.**
  - Lanelet2's deterministic matching returns every lanelet within a maximum distance (4 m in the example). Its
    probabilistic matching scores candidates using the pose's covariance and orientation.
  - An optional pass removes matches that break traffic rules, such as driving the wrong way. Its object types are
    named `Object2d` and `ObjectWithCovariance2d` [S16].
- **Where two lanelets lie over each other**, no page read says how Lanelet2's matching chooses between them.
  Analysis: matching by plane distance would return both, and the caller would have to filter, for example by height
  as Autoware's `find_nearest` does [S18].

### Options for the game

Each option is judged against the 8 m grid and a freely steered player car.

**S1. Every vehicle carries its lane identity.** The state is (lane id, station, lateral offset).

- How it works: each tick the vehicle advances along its lane. At the lane's end it moves to a successor chosen by
  route or by steering, and a lane change goes to a neighbour known from the graph.
- The grid is consulted only when the vehicle has no valid lane (spawn, reset, after leaving the road), or to check
  that it is still inside its lane.
- Pros:
  - No ambiguity at a crossing, ever.
  - The cheapest option per tick.
  - Answers do not depend on the order of a cell's contents.
  - AI cars never need a spatial lookup.
- Cons:
  - A player can steer anywhere: across a junction, onto a shoulder, through a car park. A rule for "which lane am I
    on now" is still needed, and that rule is S2 or S3.
  - The state of a car straddling two lanes must be defined.

**S2. A height window on the grid's candidates** (Autoware). Cells list lanes from every level. A query keeps the
candidates whose height at the projected station lies within ±w of the vehicle's height, then ranks them by plane
distance.

- Pros: no authored levels; the smallest change to the grid; works for free steering.
- Cons:
  - It needs the vehicle's height, which itself comes from the lane the vehicle is on: circular at spawn.
  - Where a ramp meets the level below, the heights converge and the window admits both, so it needs hysteresis
    toward the current lane.
  - Analysis: w must stay below the smallest clearance between stacked lanes, yet above the largest height error.

**S3. An integer level on every lane and every grid entry** (OSM layer, Waze, Lanelet2's 2.5D, Recast layers).

- How it works: the vehicle carries its level. The level changes only on lanes authored as ramps, which state a
  level from, a level to and the station where the switch happens. A lookup is keyed by (cell, level).
- Pros:
  - Integer comparison: exact, cheap and independent of the cut.
  - Levels are how designers talk ("deck 2", "the bridge").
  - The foot of a ramp is unambiguous, because the level is stated rather than inferred.
  - Car-park floors map directly onto levels.
- Cons:
  - Level changes must be authored, and the build tool must check them. Two lanes on one level may overlap in plan
    only inside a junction, the same check as Waze's rule and SUMO's overlap warning.
  - A helical car-park ramp passes over itself and needs one level step per turn.
  - A level is not a height (OSM's warning), so heights are still needed for meshes and physics.

**S4. Full 3D nearest** (CARLA).

- Pros: no authoring.
- Cons: needs a vehicle height from the simulation; ambiguous at the foot of a ramp; the weight of vertical against
  horizontal distance is arbitrary.

**Tie-break** (analysis). Rank candidates by a key that ignores list order: same level as before, then same lane as
before, then plane distance to the lane, then lane id. A lane's distance is the minimum over all its pieces, so cutting
a lane into more pieces only adds candidates, with results equal within rounding.

**Level switches** (analysis). A switch should sit where the lane overlaps no lane of either level in plan, for
example at the foot of an embankment. The build tool can find and validate that spot. A ramp's grid entries go into
both levels in the cells near the switch.

**Assessment** (analysis): S1 for every vehicle, S3 for re-acquiring a lane, and S2's window as a consistency check
in debug builds. That puts identity first, like SUMO's hints, and keeps levels authored, like Waze and OSM. Choosing a
level never compares floats.

---

## 4. Curves, and evaluating them with plain arithmetic

### How the formats and engines do it

- **OpenDRIVE** builds a road's reference line from a sequence of geometry elements [S5, S6, S7]:
  - straight line;
  - arc, with constant curvature;
  - spiral, whose curvature changes linearly with length, from `curvStart` to `curvEnd`;
  - parametric cubic: u(p) and v(p) in a local frame, with p either arc length or running from 0 to 1;
  - plain cubic, deprecated.

  Spirals are recommended between lines and arcs, so curvature does not jump. For the parametric cubic, p is not
  linear in arc length, and the declared length should equal the length found by numerical integration. The spiral
  page gives neither a formula nor an evaluation method.
- **Evaluating spirals.**
  - The reference implementation, odrSpiral, was first published by VIRES and is now hosted by DLR under Apache-2.0.
    It computes spirals with routines from the CEPHES library [S13]. Search summaries of its source describe these
    as Fresnel-integral routines built from polynomial approximations (search snippet only).
  - Its README calls it one possible implementation, not the only one, and gives no accuracy statement [S13].
  - Accurate clothoid evaluation needs special expansions near critical values (search snippet only, a clothoid
    fitting paper on arXiv).
- **Determinism** (search snippet only):
  - IEEE 754 fixes the results of +, −, ×, ÷ and √, but sin, exp and their relatives come from each platform's maths
    library. Those can differ in the last bit between macOS, glibc, MSVC and the web.
  - A 2017 lock-step simulation paper reports that a chaotic simulation diverged across platforms until sine was
    replaced with its own approximation. The paper's abstract page did not show these details.
  - LLVM's C library now offers correctly rounded maths functions.
- **SUMO** imports OpenDRIVE by sampling arcs, spirals and splines into polylines [S20, S22]. The resolution in
  metres is set by `opendrive.curve-resolution`, default 2.
- **Lanelet2** uses line strings only. The paper argues that "Compared to splines, they can be calculated
  efficiently" and that they can show sharp corners [S17].
- **CARLA**'s spatial index walks curved lanes in 1 m steps and starts a new segment after 1.8° of heading change
  [S46].
- **Godot**'s Curve3D bakes Béziers into points 0.2 m apart, and its sampling and closest-point helpers use those
  baked points [S71].
- **RoadRunner**'s segmented road curves are made of line, arc, spiral and parametric cubic pieces, and a clothoid fit
  is available [S50].
- **Galin et al. 2010** use piecewise clothoids, then sample them uniformly into a polyline [S80].

### Options for the game

**G1. The build tool samples every curve (arcs, spirals, Béziers) into polylines with a stated chord error.** It
writes, at every vertex, the position, station, unit heading and curvature. The run time does only segment
arithmetic.

- C2: met trivially. No angle is used at run time; headings are unit vectors.
- C3: the polyline is the definition, so reading (a) holds, and answers are equal within rounding.
- Pros:
  - One primitive everywhere, for lanes and junction paths alike.
  - Grid insertion and projection already exist.
  - Curvature and heading are available for AI speed choice and steering aids, without derivatives.
  - Meshes match the simulation exactly.
- Cons:
  - More data. Analysis: assume about 100 to 150 km of lane, 30 % of it curved, sampled at 0.5 m on curves and with
    only end points on straights. That is roughly 100,000 vertices, and at about 28 bytes each, a few megabytes.
  - The heading jumps at each vertex, though only slightly at fine spacing.
  - Authoring must keep the source curves in the editor's file, since the polyline is a derived product.

**G2. Cubic Bézier pieces evaluated at run time** (as today's junction paths are).

- C2:
  - A position at a given parameter is plain arithmetic.
  - Distance along the curve needs integration or a table. Fixed Gauss–Legendre nodes are plain arithmetic (from
    background knowledge, not read).
  - The closest point needs a solver with a fixed iteration count. That is plain arithmetic too, but the count must
    be chosen, and multiple local minima must be handled.
- C3: splitting changes the control points, so answers are equal within rounding at best, and attributes tied to the
  parameter must be split as well.
- Pros: compact; smooth; already in the code for junction paths.
- Cons: every query costs more; iteration counts become part of the determinism contract; Godot itself bakes Béziers
  into points for these same queries.

**G3. Lines and circular arcs, each arc stored as centre, radius and start and end unit vectors** (no angles).

- C2 (analysis):
  - The closest point is centre + R·(p − c)/|p − c|, which needs only a square root and a division.
  - Whether a point lies within the arc's span is a cross-product test.
  - Distance along the arc needs the angle (atan2), and a point at a given distance needs sine and cosine. So
    stations, and positions at stations, must come from tables the build tool writes, which turns G3 back into G1 for
    those queries.
- C3: an arc does not change when it is cut, but its stations still have to be stored.
- Pros: exact circles; analytical curvature; little data.
- Cons:
  - Hidden trigonometry for distance along the arc.
  - Spiral transitions are impossible at run time.
  - Rational quadratic Béziers would give exact arcs with plain arithmetic, but their parameter is not distance either
    (from background knowledge, not read).

**Assessment** (analysis): G1, with clothoids, arcs and Béziers free to use as authoring primitives in the build
tool. Junction paths should be sampled too, so lanes and junction paths become one kind of object.

---

## 5. Varying lane widths, tapers, merges and lane drops

### How the formats and engines do it

- **OpenDRIVE** [S2, S3, S4]:
  - A lane's width is a list of cubics in ds measured from the start of its lane section. Width must be at least 0,
    and one entry must sit at the section start [S4].
  - The alternative is the lane *border*, the outer edge given as a cubic in t. Width and border exclude each other,
    and a border also excludes a lane offset [S4].
  - A *lane offset* shifts the centre lane away from the reference line by a cubic in ds. It is meant for left-turn
    pockets and similar local shifts [S3].
  - A new lane section is required whenever the number of lanes changes, and sections must not have zero length.
    Zero-width lanes should not run for long distances [S2].
  - A worked merge example (scenariogeneration, MPL-2.0) narrows a 3 m lane by 0.1 m per metre, to zero over 30 m, in
    its own lane section. The narrowed lane has no successor [S49].
- **Lanelet2** [S15, S17]:
  - A lanelet has exactly one left and one right bound, and its width is whatever lies between them. The centre line
    is computed when it is absent.
  - A bound's type says whether a lane change to the neighbour is allowed.
  - A lane added to a motorway appears as a new lanelet beside the others.
- **SUMO** [S22, S23]:
  - Width is given per lane or per edge, and is used for visualisation.
  - The number of lanes changes through a sequence of edges, or through split points that create nodes.
  - Its OpenDRIVE import splits edges at every lane section, and gives driving lanes 3.65 m when no width is set.
- **OSM** [S56, S57]:
  - `width` is the carriageway, kerb to kerb; `width:lanes` gives each lane's width.
  - `lanes` counts motor-traffic lanes. The way is split where a lane starts or ends.
  - `width:lanes:start` and `width:lanes:end` describe gradual narrowing.
- **Godot Road Generator** sets lane count, lane width and shoulder per road point; the values blend between
  neighbouring points [S65, S66].

### Options for the game

**W1. A width on every centre-line vertex, linear between vertices.**

- Pros: trivial.
- Cons: tapers must start and end on vertices; resampling changes widths; breaks C3 reading (a) unless inserted
  vertices get interpolated widths.

**W2. Width as a profile over station, with its own breakpoints.** Pieces are linear for tapers, optionally cubic for
smooth widening. A lane drop is a width that falls to 0 at the lane's end: the lane has no successor, and the next set
of lanes begins, following OpenDRIVE's section rule.

- Pros: the smallest change from "one width"; plain arithmetic; independent of the cut; a taper is two numbers, its
  start and end station.
- Cons: neighbouring lanes' widths must agree with their centre lines, or gaps and overlaps appear, so the build tool
  must check them.

**W3. Lane boundaries as polylines of their own** (Lanelet2), with the centre line derived.

- Pros:
  - Width is exact everywhere.
  - Each boundary can carry its marking (solid or dashed), which decides whether a lane change is legal: a
    driving-test rule.
  - Shared boundaries remove gaps by construction.
- Cons: matching becomes point-in-lane-polygon, or distance to two lines; more data; the centre line, which AI needs,
  must be derived.

**W4. One reference line per carriageway, plus widths ordered outward** (OpenDRIVE with lane offset).

- Pros: adjacency, and no gaps, by construction; one line to edit.
- Cons: lanes become offset curves of a polyline, which need care (mitres) at sharp vertices; each query computes
  lateral positions from cumulative widths.

**Assessment** (analysis): W2 now, because it fits the current lane-polyline model. W3 if markings and lane-change
legality are modelled per boundary. The build tool can write both from one authored reference line, with W4 as the
authoring form.

---

## 6. Roundabouts

### How the formats and engines do it

- **OpenDRIVE** has no roundabout element [S8, S10].
  - A roundabout is built from junctions joined by ordinary roads. *Junction groups* mark the junctions that belong to
    one roundabout, so routing treats them as one; the page shows a three-junction example.
  - The values of the group-type enumeration were not on the page.
  - A road-generation tool from RWTH Aachen ships a roundabout template, because building one by hand from junctions
    is tedious (search snippet only).
- **OSM** [S59]:
  - `junction=roundabout` goes on the ring. It implies one-way travel, gives ring traffic priority, and expects each
    entry to join the ring at its own node.
  - `junction=circular` is for rotaries, where ring traffic yields to some entries.
  - `highway=mini_roundabout` is for a traversable centre island, and may be mapped as a single node.
- **SUMO** [S20, S23]: a roundabout element lists its edges. Ring edges get right of way over entries, and turning
  around is disabled for traffic entering from outside. netconvert guesses roundabouts by default.
- **CARLA**: Town03 has a central roundabout [S32]. Town12 and Town13 have large roundabout junctions [S39, S40].
  Town15 has many roundabouts, per the 0.9.15 release notes [S43].
- **Lanelet2**: a roundabout would be lanelets plus right-of-way regulatory elements (from background knowledge, not
  read). The paper shows such elements only at a plain junction [S17].
- **Godot Road Generator** ships roundabout prefabs [S66].

### Options for the game

**R1. The ring as ordinary lanes between small junctions, one per arm** (the OpenDRIVE and OSM pattern). The ring's
lanes and junctions carry a roundabout id, which the rules read: priority to the ring, signalling on exit, no
stopping, lane choice.

- Pros: no new run-time concept; reuses lane matching, levels and widths; the rules engine reads one id.
- Cons: tedious to author by hand, as RWTH notes.

**R2. The roundabout as a parametric authoring object** (centre, radii, lane count, and arms with angles and widths).
The build tool expands it into R1.

- Pros: designers edit a handful of numbers; the geometry is exact, since sine and cosine are allowed offline; entry
  and exit curves are consistent.
- Cons: work in the build tool; non-circular forms (ovals, turbo roundabouts with spiral lanes) need templates of
  their own.

**R3. A mini-roundabout as one junction**, whose paths curve around a painted, traversable centre.

- Pros: cheap; common in British towns (from background knowledge, not read).
- Cons: separate rules. Who gives way, and when a vehicle may drive over the island, differ by country (from
  background knowledge, not read).

**Assessment** (analysis): R2 producing R1, with R3 as a separate kind of junction.

---

## 7. Terrain, and what lies off the road

### How the formats and engines do it

- **OpenDRIVE**: no terrain element was found in the pages read [S1, S9, S22].
  - It describes the road surface: the reference line, the lateral profile and OpenCRG data for fine surfaces [S1].
    Version 1.8 adds junction surfaces [S9].
  - Lane types such as sidewalk, border and shoulder describe the road's edges. SUMO's importer skips them by default
    [S22].
- **SUMO** uses a heightmap only to give the network its z [S19].
- **Lanelet2** has *areas* for undirected traffic, such as parking lots, squares and green spaces, with outer bounds
  and holes [S15, S17]. The paper wants maps to cover passable regions even off the road [S17].
- **CARLA**: a custom map is a mesh (FBX) plus an OpenDRIVE file. After import, the map is customised with
  sub-levels, weather, landscape population, road painting, procedural buildings and traffic signs [S44]. The terrain
  itself is an Unreal landscape (from background knowledge, not read).
- **Galin et al. 2010** [S80]:
  - The road excavates the terrain and builds embankments, and vegetation is removed in its corridor.
  - Where the terrain lies above the road by more than one threshold, the road becomes a tunnel. Where the road lies
    above the terrain by more than another threshold, it becomes a bridge.

### Godot add-ons for roads and terrain

| Add-on | Licence as stated | State | What matters here |
|---|---|---|---|
| Terrain3D [S67, S68, S69] | MIT | v1.1.0, Godot 4.5–4.8; actively developed | C++ GDExtension. Heightmap terrain from 64 m to 65.5 km a side, in regions; holes, up to 32 textures, mesh LODs, foliage instancing. Mobile and Compatibility renderers listed as fully supported (Compatibility since Terrain3D 1.0 with Godot 4.4). Android and iOS reported working but called "a bit experimental"; some phones may not fully support texture arrays. A search snippet of an older copy of its docs said the opposite about the Compatibility renderer; the page read wins. |
| HTerrain, heightmap plugin [S70] | MIT per its asset-library listing (search snippet only); the repository page names no licence | Bug fixes only; master targets Godot 4.6+ | Pure GDScript; holes, LOD, grass. |
| Godot Road Generator [S65, S66] | MIT | Not feature complete; Godot 4.4+ on main | Roads from road points. Lanes with an agent helper that follows them. Procedural and prefab intersections, including roundabouts and ramps. Flattens Terrain3D terrain to the road, with margins and falloff. Whether a road point stores its own height was not stated in the pages read. |
| ProtonScatter | MIT (search snippet only) | Rewritten for Godot 4 (search snippet only) | Scattering tool; whether it emits MultiMeshes was not confirmed. |

### Options for the game

**T1. Heightmap ground**, a regular grid of integer heights. The build tool flattens road corridors and cuts tunnel
and car-park portals as holes. The simulation samples the grid only off the road, by bilinear interpolation (plain
arithmetic).

- Pros: one ground for verges, fields and hills; Terrain3D, or a small custom chunked mesh, can draw it; holes solve
  portals.
- Cons:
  - Analysis: the rendered triangles and the simulation's interpolation can disagree.
  - Terrain3D's texture arrays may not work on the weakest phones [S69].
  - Analysis: the grid costs memory. A 2 km × 2 km city is 4 million samples at 1 m spacing, or 1 million at 2 m.

**T2. Ground as static triangle meshes built offline**: a coarse grid with the road corridors stitched in, cut into
chunks. The simulation uses the same triangles, with barycentric interpolation (plain arithmetic).

- Pros:
  - What is drawn is what is driven.
  - No terrain system at run time.
  - Ordinary meshes with baked light render on the Compatibility renderer.
  - Chunks double as units for visibility ranges and lightmaps.
- Cons: no sculpting at run time (not needed); the build tool does the triangulation; triangle lookup needs its own
  grid.

**T3. No ground in the simulation.** Anything outside lanes and areas is "off road", a fault or a reset, and the
ground is visual only.

- Pros: the least work; the test scores only driving on roads.
- Cons: a car that leaves the road must still rest on something, so grass verges, car-park areas and run-off zones
  need at least areas (Lanelet2 style).

**Assessment** (analysis): T2, or T3 with areas, for the first city; T1 if large open hills arrive.

### Procedural generation over terrain (item 7)

- **Parish and Müller 2001** (only secondary sources read):
  - Roads grow from an extended L-system steered by *global goals* (street patterns such as grid, radial or
    branching; population density) and *local constraints*: water and park boundaries, elevation, and snapping to
    nearby streets to form junctions.
  - A third-party presentation [S82] describes the growth rules: segments that come near a street are adjusted into a
    junction, and segments that hit water or parks are shortened or rotated. That presentation does not discuss
    elevation; the elevation constraint comes from a course summary seen as a search snippet.
  - For a hand-made city: a generator of minor streets between arterials placed by hand.
- **Galin et al. 2010** [S80]:
  - A weighted anisotropic shortest path (A*) on a grid. Large neighbourhood masks avoid paths that turn only in 45°
    steps; a mask size of 5 proved a good balance.
  - Cost terms cover slope, curvature, water depth and vegetation. Bridges and tunnels are long arcs with costs of
    their own, set by bridge height and tunnel depth, and stochastic sampling cuts the cost of searching them.
  - The path then becomes piecewise clothoids, is sampled and labelled, and the terrain is excavated.
  - For a hand-made city: an offline tool that connects two points across hills for rural roads, with its output
    frozen into the file.
- **Galin et al. 2011** (search snippet only): extends the method to hierarchical networks between settlements,
  merging paths into junctions.
- **Chen et al. 2008** [S81]:
  - A tensor field is built from design elements the user places (grid and radial patterns), from boundaries such as
    coastlines, and from a height map.
  - For the height map, the field's minor eigenvector follows the terrain gradient. Streets are traced along both
    eigenvector fields, so one family of streets runs up the slope and the other along the contours. The paper notes
    that major and minor eigenvectors are not the same thing as major and minor roads.
  - The street graph has two levels of roads, major and minor. Brush strokes, smoothing, noise and rotation fields
    edit the field locally.
  - For a hand-made city: districts of organic streets on slopes, which a designer can steer.
- **Emilien et al. 2012** (search snippet only): villages on arbitrary terrain, from roads down to parcels and
  buildings.
- Analysis: any generator must run in the build tool, with its output stored. Generating on the phone would fall
  under C2. None of these methods needs real map data, so C5 is unaffected.

### Rendering cost on a 200-dollar phone (item 8)

- **Renderer** [S72]:
  - The docs pair the Compatibility renderer (OpenGL) with older and low-end hardware. Mobile needs Vulkan, Metal or
    Direct3D 12. Forward+ is described as poorly optimised on mobile.
  - Limits: 8 omni or spot lights per mesh in both Compatibility and Mobile, and 2 reflection probes per mesh in
    Compatibility.
  - LightmapGI renders in Compatibility, but baking needs RenderingDevice hardware.
  - Neither renderer has SDFGI, VoxelGI or SSIL, and Mobile has no SSAO.
- **Baked light** [S73]:
  - Lightmaps use very few resources at run time and work on low-end and mobile devices.
  - They are static only; moving objects get indirect light from probes.
  - Meshes need a UV2 channel, and at most 8 LightmapGI nodes render at once.
- **Trees** [S74, S75]: a MultiMesh draws many instances in one draw call but culls them only as a whole, so the docs
  suggest splitting MultiMeshes by area. Visibility ranges work on MultiMeshInstance3D [S75].
- **Visibility ranges** [S75]: begin and end distances, with margins. The "Disabled" fade mode is the fastest, while
  "Self" forces transparent rendering. Visibility parents give hierarchical LOD: a merged block mesh far away, single
  buildings up close.
- **Occlusion culling** [S76]:
  - Occluders are rasterised on the CPU, and the gain is largest on the Mobile renderer, which has no depth prepass.
  - It helps scenes with rooms and walls (analysis: tunnels and car parks), at a CPU cost.
  - MultiMesh and CSG are not baked as occluders.
  - The page gives no numbers and does not mention the Compatibility renderer.
- **Terrain3D on phones** [S69]: keep regions at 64 to 256 (128 for the widest Android coverage); use PNG or TGA
  rather than DDS; enable ETC2/ASTC compression.
- **Numbers**:
  - The only frame times found were measured on a Pixel 8 Pro, a high-end phone, not the target class. A simple
    scene went from about 50 fps to the screen's refresh rate after a fix to load and store operations [S77]. A
    heavier demo went from about 33 to 43 fps after shader changes [S78].
  - A 2015 Arm post advises no more than a few hundred draw calls per frame [S79].
  - No published numbers for a 200-dollar phone were found.
- **Heightmap or meshes for the ground**: Terrain3D uses texture arrays, which some phones may not fully support
  [S69]. It is described as a GPU-driven clipmap terrain (search snippet only). Analysis: static chunk meshes need
  neither, and they bake into lightmaps like any other mesh.
- **A likely recipe** (analysis, to be measured on a real device):
  - static chunked meshes for roads and ground, keeping draw calls in the low hundreds;
  - trees as one MultiMesh per chunk, with visibility ranges;
  - baked lightmaps;
  - box occluders for tunnels, car parks and dense blocks;
  - the Compatibility renderer on the weakest devices.

---

## 8. Car parks with ramps and levels

### How the formats and engines do it

- **OSM** [S52, S60]:
  - The car park is `amenity=parking`, with `parking=multi-storey`, `underground` or `rooftop` [S60].
  - `level` is the floor number (0 at ground, negative for basements) and may be used on roads inside parking
    structures [S52].
  - Aisles are service roads with `service=parking_aisle`, plus `covered`, `level` and `layer` as needed (search
    snippet only).
  - A help answer recommends mapping the ramps between levels (search snippet only).
  - Whether to use `level` or `layer` inside a garage is unsettled on the forum (search snippet only).
  - `amenity=parking_entrance` joins the street to an underground or multi-storey car park (search snippet only).
- **Lanelet2**: parking lots are areas of undirected traffic, which may have several entries and exits [S15, S17].
  Autoware's valet-parking conventions put parking spots in areas of a parking-spot subtype, and express two-way aisles
  as two overlapping, opposite lanelets (search snippet only).
- **OpenDRIVE**: parking spaces are objects of type `parkingSpace`, with access rules (search snippet only, spec
  section 13.7).
- **CARLA**: Town05 has a car park filling a whole city block, and a road passing beneath a building [S34].
- **What is missing**: no source read describes how a lane-level map encodes the ramps between floors of a car park.
  The options below are untested proposals.

### Options for the game (untested proposals)

**K1. Decks as levels (S3).**

- Each deck is a level with its own flat height (a constant H2 profile).
- Aisles are lanes: a two-way aisle is two opposite lanes, or one two-way lane. Bays are rectangles attached to aisles.
- Ramps are lanes whose level changes at a stated station and whose profile climbs between deck heights. Split-level
  car parks use half-levels.
- Pros: reuses everything; the vehicle carries its level.
- Cons: a helical ramp needs one level step per turn; a four-deck car park puts four levels in the same 8 m cells.

**K2. A car park as a sub-network with its own local grid and level table**, joined to the street network by entrance
lanes. The simulation switches tables at the entrance.

- Pros: isolates crowded cells; levels stay local to the building; one car park can be a prefab placed in many parts
  of the city.
- Cons: logic at each entrance; the vehicle's identity must carry across it.

**K3. Decks as drivable areas** (Lanelet2 areas), with bays as polygons and ramps as lanes.

- Pros: free manoeuvring, which parking practice needs; whether a car sits in its bay is a polygon-containment test
  (plain arithmetic).
- Cons: the rules engine must handle areas without lanes, and AI cars need paths through areas.

Underground car parks beneath terrain need portals cut (T1 holes, or openings in T2 meshes), and they benefit from
occlusion culling.

**Assessment** (analysis): K1, with K3 for the decks if free manoeuvring is a teaching goal; K2 later, if there are
many car parks.

---

## 9. OpenStreetMap vocabulary (item 3, vocabulary only)

| Tag | What it says |
|---|---|
| `layer` [S51] | Vertical order where features cross or overlap; about −5 to 5; default 0. Crossing ways share no node. Not a height, and a negative value does not mean underground (`location=underground` says that). |
| `bridge` [S53] | The way passes over a bridge. Values: `yes`, `viaduct`, `cantilever`, `movable`, `trestle`, `boardwalk`, `covered`, `aqueduct`, `low_water_crossing`. Split the way where it meets solid ground, end the bridge before a junction, usually `layer=1`. `bridge:structure` gives the design; `man_made=bridge` maps the outline. |
| `tunnel` [S54] | The way runs underground or through a structure. Values: `yes`, `building_passage`, `culvert`, `avalanche_protector`, `flooded`. Usually `layer=-1` (metros `-2`). |
| `level` [S52] | Building floor, counted from 0, negative below ground; also used on ways inside parking structures; `level:ref` holds the floor's label. |
| `incline` [S55] | Grade, preferably in percent (degrees allowed). The sign follows the way's direction; `up` or `down` when the value is unknown. Tag the steep section with its practical maximum; road values typically lie within ±25 %. |
| `width` [S56] | Actual width in metres. For roads, kerb to kerb, including on-street cycle and parking lanes but excluding pavements. `width:lanes` gives each lane; `est_width` is an estimate; `maxwidth` is a legal limit. |
| `lanes` [S57] | Number of lanes for motor traffic, excluding parking and cycle lanes; `lanes:forward`, `lanes:backward`, `lanes:both_ways`; `turn:lanes`, `change:lanes`. Split the way where a lane starts or ends; `width:lanes:start` and `:end` describe narrowing. |
| `cycleway` with `:left`, `:right`, `:both` [S58] | `lane` (painted, refined by `cycleway:lane=advisory` or `exclusive`), `shared_lane` (shared-lane arrows), `share_busway`, `track` (physically separated), `separate` (mapped as its own way), `no`. The `opposite*` values are deprecated. Separate paths are `highway=cycleway`. |
| `junction=roundabout` [S59] | A ring with right of way, implying one-way travel, drawn in the direction of traffic. `junction=circular` is for rotaries; `highway=mini_roundabout` is for a traversable island. |
| `parking` [S60] | Used with `amenity=parking`: `surface`, `multi-storey`, `underground`, `rooftop`, `carports`, `garage_boxes`, `sheds`. Street parking is mapped with `parking:left`, `:right` and `:both`. |

---

## 10. CARLA's towns, designed for coverage

The descriptions differ between versions of the documentation. Where they conflict, both are reported and neither is
chosen. "Current" means the latest documentation's town page; "0.9.14" means the Maps page of that version [S29].
A dash (—) means the pages read do not mention the feature for that town; it does not mean the town lacks it.

| Town | Designed coverage, as documented | Junctions | Roundabout | Bridges, over and under | Tunnel | Highway | Rural, hills | Conflicts and notes |
|---|---|---|---|---|---|---|---|---|
| Town01 [S28, S29, S30] | Small, simple town split by a river | Numerous simple T junctions | — | Several small bridges over the river | — | — | Conifers; no elevation mentioned | 0.9.14: "basic layout" of T junctions |
| Town02 [S28, S29, S31] | Small; residential and commercial | Numerous simple T junctions | — | — | — | — | — | 0.9.14: like Town01 but smaller |
| Town03 [S28, S29, S32] | Larger urban downtown | Many 4-way and T junctions, a cul-de-sac; 0.9.14: a 5-lane junction | Central roundabout | Underpass and overpasses; raised metro track | 0.9.14 says tunnel; current page says underpass | — | 0.9.14: uneven terrain | Tunnel or underpass is unresolved |
| Town04 [S28, S29, S33] | Small town among mountains | Short streets and junctions | — | Interchange at the figure-of-8 crossing: underpass, overpass, circular slip roads | — | Multi-lane figure-of-8 "infinite" ring road | Mountain backdrop | 0.9.14: an infinite loop with a highway and a small town |
| Town05 [S28, S29, S34] | Urban, with conifer-covered hills behind | Numerous large junctions; dual-lane and large multi-lane roads; 0.9.14: squared grid, cross junctions, several lanes per direction for lane changes | — | Catalogue and 0.9.14: a bridge. Current page: raised highway, road beneath a building | — | Raised highway as a ring road | Hills as backdrop | A car park fills one block. Bridge or raised highway: the versions differ |
| Town06 [S28, S29, S35] | Low density, large multi-lane roads | Four parallel 4- to 6-lane roads joined by slip roads; a Michigan left; culs-de-sac; turning lanes | — | — | — | Highways with many entrances and exits | — | Ships in a separate download |
| Town07 [S28, S29, S36] | Rural community | Simple junctions; unmarked roads; residential parking streets | — | One short bridge over water | — | — | Rural; catalogue: narrow roads, hardly any traffic lights | No elevation mentioned |
| Town08, Town09 [S28] | Secret, unseen towns for the leaderboard | — | — | — | — | — | — | Not described |
| Town10 [S28, S29, S37] | Downtown: skyscrapers, boulevard, ocean promenade | Grid with varied junction layouts, including a 4-way yellow-box junction; turning lanes, central reservations, many marking types, crossings and signal types | — | — | — | — | — | 0.9.14: avenue or promenade, realistic textures |
| Town11 [S28, S38] | First Large Map (0.9.12), a proof of concept; undecorated | Long single-lane roads with clusters of grid junctions | — | — | — | — | Some hills and elevation changes | No buildings, pavements or vegetation |
| Town12 [S39, S42] | Large Map, 10 × 10 km in 36 tiles: high-rise downtown grid, dense and sparse residential, rural farmland | Grid downtown; single-lane interurban roads | Roundabout junctions in the highway and intersection network | — | — | 3- to 4-lane highways and a ring road | Rural farmland; lakes and ponds | Hills, bridges and tunnels not mentioned |
| Town13 [S40, S43] | Large Map, 10 × 10 km in 36 tiles; companion to Town12 as a train–test pair | Downtown, residential and rural; unmarked dirt roads; single-lane interurban roads | Large roundabouts | A causeway over a large lake | — | 3- to 4-lane highways and a ring road | Rural farmland | Built so that training on one town and testing on the other exposes overfitting |
| Town14 | — | — | — | — | — | — | — | Not in the catalogue read |
| Town15 [S41, S43] | Follows the road layout of a real university campus | Release notes: traffic calming, roadside parking | Many, per the release notes | — | — | — | — | Derived from a real layout, so reference only under C5 |

**Tool chain** [S43, S44, S45]:

- A custom CARLA map is an OpenDRIVE file plus an FBX mesh. RoadRunner is the recommended tool for both.
- Import goes through `make import` or the RoadRunner plugin on a source build. A Docker route exists only on Linux,
  and maps imported that way cannot be customised in the editor.
- After import come sub-levels, default weather, landscape population, road painting, procedural buildings and traffic
  signs.
- Version 0.9.15 added an experimental tool that builds maps from OpenStreetMap data, and an experimental procedural
  building tool.
- No page read says how the stock towns were built.
- CARLA's code is MIT and its assets are CC-BY. Under C5 the towns are reference material only.

---

## 11. Licences of the tools named

| Tool | Licence, as its page states it | Fits C5 for shipped code? |
|---|---|---|
| ASAM OpenDRIVE | A standard; the licence of the specification text was not checked | Used as vocabulary only |
| odrSpiral [S13] | Apache-2.0 | Yes; needed only by a build tool that evaluates spirals |
| Lanelet2 [S14] | BSD-3-Clause | Yes |
| SUMO | EPL-2.0 OR GPL-2.0-or-later (search snippet only) | No; ideas only |
| CARLA [S45] | Code MIT; assets CC-BY; Unreal Engine under its own terms | Code yes; towns as reference only |
| esmini | Not read | — |
| scenariogeneration [S49] | MPL-2.0 | No |
| osm2streets [S83] | Apache-2.0 | Yes, but it turns OSM data into lanes, which an empty-file city does not need |
| Recast and Detour [S64] | Zlib | Yes |
| Godot Road Generator [S65] | MIT | Yes; not feature complete |
| Terrain3D [S67] | MIT | Yes; C++ GDExtension; phones "a bit experimental" |
| HTerrain [S70] | MIT per its asset-library listing (search snippet only) | Probably; bug fixes only |
| ProtonScatter | MIT (search snippet only) | Probably |
| OpenTTD | GPL (from background knowledge, not read) | No; ideas only |
| Autoware | Not read | — |
| Cities: Skylines, RoadRunner, HERE, Waze | Proprietary products | No; ideas only |

---

## 12. What could not be read or verified

**Pages that failed or loaded the wrong content:**

- Cities: Skylines: the developers' road-modding diary (an error page, then HTTP 500) and the TM:PE wiki pages (the
  fetch returned only the repository's front page). The five road variants come from a search summary only.
- The Cities: Skylines II modding guide: only its navigation sidebar loaded. The per-segment 3D Bézier and the node
  elevation are search snippets only.
- HERE z-level documentation: both pages returned 404.
- Lanelet2 pages on docs.ros.org were blocked by bot protection. The GitHub copies were read instead. The routing
  graph's participant height is a search snippet only.
- Terrain3D's older "mobile and web" page returned 404, so its platforms page was read instead. A search snippet of
  the old page contradicts the platforms page about the Compatibility renderer.
- The Parish and Müller 2001 paper: one copy refused access (HTTP 403), and the ACM copy needs an account. Only a
  third-party presentation and search snippets were read. Whether elevation is one of its local constraints rests on a
  snippet.

**Read only as search snippets:**

- Galin et al. 2011 and Emilien et al. 2012 (abstracts).
- The clothoid-evaluation papers.
- The claims about floating-point determinism across platforms. The lock-step paper's abstract page did not cover
  them.
- RoadRunner's bridge tutorial (that crossing roads make an intersection by default).
- The road-design figures: crown percentage, superelevation rates, the parabola formula.
- The OSM parking-aisle, ramp and parking-entrance guidance.
- Autoware's valet-parking map conventions.
- OpenDRIVE's parking-space objects.
- Recast's heightfield layers.
- The licences of SUMO, HTerrain and ProtonScatter.

**Not found in the pages read:**

- A SUMO statement that edges interact only at shared junctions.
- How Lanelet2 matches a vehicle where two lanelets lie over each other.
- A figure of "about 100 draw calls per render target". Only "a few hundred draw calls per frame" was read [S79].
- How CARLA's stock towns were built, and any description of Town14.
- Whether a Godot Road Generator road point stores its own height.
- Any encoding of car-park ramps in a lane-level map.
- Any rendering numbers for a phone of about 200 US dollars.
- The values of OpenDRIVE's junction-group type enumeration, and any accuracy statement for spiral evaluation.

**Method note.** Several searches included the names of paper authors, some of whom the brief itself names, and one
included an add-on author's handle. That breaks the brief's rule against names in searches. No project name, email
address or file path was used in a search.

---

## Sources (all read 2026-12-08)

ASAM OpenDRIVE 1.8.0 specification (base URL
`https://publications.pages.asam.net/standards/ASAM_OpenDRIVE/ASAM_OpenDRIVE_Specification/1.8.0/specification/`):

- S1 10.5 Road elevation methods — `…/10_roads/10_05_elevation.html`
- S2 11.3 Lane sections — `…/11_lanes/11_03_lane_sections.html`
- S3 11.4 Lane offset — `…/11_lanes/11_04_lane_offset.html`
- S4 11.6 Lane geometry — `…/11_lanes/11_06_lane_geometry.html`
- S5 9.1 Introduction to geometries — `…/09_geometries/09_01_introduction.html`
- S6 9.4 Spiral — `…/09_geometries/09_04_spiral.html`
- S7 9.6 Parametric cubic curve — `…/09_geometries/09_06_param_poly3.html`
- S8 12.4 Connecting roads — `…/12_junctions/12_04_connecting_roads.html`
- S9 12.11 Junction elevation grid — `…/12_junctions/12_11_junction_elevation_grid.html`
- S10 12.13 Junction groups — `…/12_junctions/12_13_junction_groups.html`
- S11 13.11 Tunnels — `…/13_objects/13_11_tunnels.html`
- S12 13.12 Bridges — `…/13_objects/13_12_bridges.html`

Other sources:

- S13 odrSpiral — https://github.com/DLR-TS/odrSpiral
- S14 Lanelet2 repository — https://github.com/fzi-forschungszentrum-informatik/Lanelet2
- S15 Lanelet2 primitives guide — https://github.com/fzi-forschungszentrum-informatik/Lanelet2/blob/master/lanelet2_core/doc/LaneletPrimitives.md
- S16 Lanelet2 matching — https://github.com/fzi-forschungszentrum-informatik/Lanelet2/tree/master/lanelet2_matching
- S17 Lanelet2 paper (2018), PDF pages 1–6 seen — https://www.mrt.kit.edu/z/publ/download/2018/Poggenhans2018Lanelet2.pdf
- S18 Autoware lanelet2 utils — https://autowarefoundation.github.io/autoware_core/main/common/autoware_lanelet2_utils/
- S19 SUMO, elevation — https://sumo.dlr.de/docs/Networks/Elevation.html
- S20 SUMO, netconvert options — https://sumo.dlr.de/docs/netconvert.html
- S21 SUMO, OSM import — https://sumo.dlr.de/docs/Networks/Import/OpenStreetMap.html
- S22 SUMO, OpenDRIVE import — https://sumo.dlr.de/docs/Networks/Import/OpenDRIVE.html
- S23 SUMO, plain XML — https://sumo.dlr.de/docs/Networks/PlainXML.html
- S24 SUMO, TraCI change vehicle state (`moveToXY`) — https://sumo.dlr.de/docs/TraCI/Change_Vehicle_State.html
- S25 sumo-user reply, 2020-10-06 — https://www.eclipse.org/lists/sumo-user/msg08020.html
- S26 sumo-user reply, 2023-05-26 — https://www.eclipse.org/lists/sumo-user/msg13094.html
- S27 sumo-user reply on pedestrian crossings, 2018-02-22 — https://www.eclipse.org/lists/sumo-user/msg00868.html
- S28 CARLA catalogue — https://carla.readthedocs.io/en/latest/catalogue/
- S29 CARLA 0.9.14, maps and navigation — https://carla.readthedocs.io/en/0.9.14/core_map/
- S30–S41 CARLA town pages — https://carla.readthedocs.io/en/latest/map_town01/ (likewise `map_town02/`,
  `map_town03/`, `map_town04/`, `map_town05/`, `map_town06/`, `map_town07/`, `map_town10/`, `map_town11/`,
  `map_town12/`, `map_town13/`, `map_town15/`; S30 = Town01 … S41 = Town15 in that order)
- S42 CARLA 0.9.14 release notes — https://www.carla.org/2022/12/23/release-0.9.14/
- S43 CARLA 0.9.15 release notes — https://carla.org/2023/11/10/release-0.9.15/
- S44 CARLA custom map overview — https://carla.readthedocs.io/en/latest/tuto_M_custom_map_overview/
- S45 CARLA repository (licence) — https://github.com/carla-simulator/carla
- S46 CARLA road map source (nearest waypoint, R-tree) — https://carla.org/Doxygen/html/d9/d5a/road_2Map_8cpp_source.html
- S47 CARLA OpenDRIVE profiles parser source — https://carla.org/Doxygen/html/d4/d6a/ProfilesParser_8cpp_source.html
- S48 esmini, positioning — https://esmini.github.io/positioning.html
- S49 scenariogeneration lane-merge example — https://pyoscx.github.io/examples/xodr/lane_number_change_merge.html
- S50 MathWorks RoadRunner road object — https://www.mathworks.com/help/roadrunner/ref/road.html
- S51 OSM `layer` — https://wiki.openstreetmap.org/wiki/Key:layer
- S52 OSM `level` — https://wiki.openstreetmap.org/wiki/Key:level
- S53 OSM `bridge` — https://wiki.openstreetmap.org/wiki/Key:bridge
- S54 OSM `tunnel` — https://wiki.openstreetmap.org/wiki/Key:tunnel
- S55 OSM `incline` — https://wiki.openstreetmap.org/wiki/Key:incline
- S56 OSM `width` — https://wiki.openstreetmap.org/wiki/Key:width
- S57 OSM `lanes` — https://wiki.openstreetmap.org/wiki/Key:lanes
- S58 OSM `cycleway` — https://wiki.openstreetmap.org/wiki/Key:cycleway
- S59 OSM `junction=roundabout` — https://wiki.openstreetmap.org/wiki/Tag:junction%3Droundabout
- S60 OSM `parking` — https://wiki.openstreetmap.org/wiki/Key:parking
- S61 Waze, overpasses, underpasses and bridges — https://www.waze.com/discuss/t/overpasses-underpasses-and-bridges/379513
- S62 OpenTTD landscape documentation — https://sources.debian.org/src/openttd/15.1-1/docs/landscape.html
- S63 OpenTTD track types source — https://docs.openttd.org/source/d3/ddf/track__type_8h_source
- S64 Recast Navigation repository — https://github.com/recastnavigation/recastnavigation
- S65 Godot Road Generator — https://github.com/TheDuckCow/godot-road-generator
- S66 Godot Road Generator tutorial — https://github.com/TheDuckCow/godot-road-generator/wiki/A-getting-started-tutorial
- S67 Terrain3D repository — https://github.com/TokisanGames/Terrain3D
- S68 Terrain3D releases — https://github.com/TokisanGames/Terrain3D/releases
- S69 Terrain3D platforms — https://terrain3d.readthedocs.io/en/latest/docs/platforms.html
- S70 HTerrain repository — https://github.com/Zylann/godot_heightmap_plugin
- S71 Godot Curve3D — https://docs.godotengine.org/en/stable/classes/class_curve3d.html
- S72 Godot renderers — https://docs.godotengine.org/en/stable/tutorials/rendering/renderers.html
- S73 Godot LightmapGI — https://docs.godotengine.org/en/stable/tutorials/3d/global_illumination/using_lightmap_gi.html
- S74 Godot MultiMesh — https://docs.godotengine.org/en/stable/tutorials/performance/using_multimesh.html
- S75 Godot visibility ranges — https://docs.godotengine.org/en/stable/tutorials/3d/visibility_ranges.html
- S76 Godot occlusion culling — https://docs.godotengine.org/en/stable/tutorials/3d/occlusion_culling.html
- S77 Arm, Godot on Arm GPUs, part 1 — https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/optimizing-3d-scenes-in-godot-on-arm-gpus
- S78 Arm, Godot on Arm GPUs, part 2 — https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/optimizing-3d-scenes-in-godot-on-arm-gpus-part-2
- S79 Arm, Mali performance 5 (2015) — https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/mali-performance-5-an-application-s-performance-responsibilities
- S80 Galin et al., Procedural Generation of Roads (Eurographics 2010), PDF pages 1–8 seen — https://perso.liris.cnrs.fr/egalin/Articles/2010-roads.pdf
- S81 Chen et al., Interactive Procedural Street Modeling (SIGGRAPH 2008), PDF pages 1–4 seen — https://web.engr.oregonstate.edu/~zhange/images/street_sig08.pdf; project page https://www.sci.utah.edu/~chengu/street_sig08/street_project.htm
- S82 Procedural cities presentation (third party, on Parish and Müller 2001) — https://phiresky.github.io/procedural-cities/presentation.html
- S83 osm2streets repository — https://github.com/a-b-street/osm2streets

Seen only as search snippets, or failed to load (not counted as read):

- RoadRunner "Create Bridges" video — https://in.mathworks.com/videos/roadrunner-creating-bridges-1600943219627.html
- Cities: Skylines road-modding diary — https://forum.paradoxplaza.com/forum/threads/cities-skylines-green-cities-dev-diary-8-road-modding.1050864/page-2
- Cities: Skylines II modding guide — https://ps1ke.github.io/Cities-Skylines-2-Modding-Guide/Game/Net/Elevation
- Lanelet2 routing (ROS documentation) — https://docs.ros.org/en/jazzy/p/lanelet2_routing/
- Recast heightfield layers — https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Navmesh/rcBuildHeightfieldLayers
- Determinism — https://docs.rs/alice-det-math ; https://arxiv.org/abs/1705.09704 ; https://devblogs.microsoft.com/cppblog/bringing-correctly-rounded-math-to-production-with-llvm-libc/
- Clothoid evaluation — https://arxiv.org/abs/1209.0910
- Road design — https://www.txdot.gov/manuals/des/rdw/chapter-4--basic-design-criteria/4-7-horizontal-alignment.html ; https://en.wikibooks.org/wiki/Fundamentals_of_Transportation/Vertical_Curves
- Galin et al. 2011 — https://diglib.eg.org/items/33f74b9d-6792-4d51-8c32-c1d6c1824ea0
- Emilien et al. 2012 — https://hal.archives-ouvertes.fr/hal-00694525
- RWTH RoadGeneration input documentation — https://ika-rwth-aachen.github.io/RoadGeneration/inputdoc.html
- OSM parking guidance — https://help.openstreetmap.org/questions/79603/parking-aisles-in-underground-multi-storey ; https://wiki.openstreetmap.org/wiki/Tag:service=parking_aisle
- Autoware valet-parking Lanelet2 conventions — https://autowareauto.readthedocs.io/en/release/lanelet2-map-for-autoware-auto.html
- OpenDRIVE 13.7, parking access rules — https://publications.pages.asam.net/standards/ASAM_OpenDRIVE/ASAM_OpenDRIVE_Specification/1.8.0/specification/13_objects/13_07_access_rules_parking.html
- SUMO licences — https://sumo.dlr.de/docs/Libraries_Licenses.html
- ProtonScatter — https://codeberg.org/hungryproton/proton_scatter
- HERE z-levels (404) — https://docs.here.com/gis-data-suite/docs/z-level-crossings-table-z_level_crossings
- Terrain3D older mobile page (404) — https://terrain3d.readthedocs.io/en/latest/docs/mobile_web.html
