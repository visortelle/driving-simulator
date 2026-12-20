# Driving Simulator: development plan

Since 2026-12-06 the project has been in the repository's tracker, under its root task T-2085, and its stages are
planned there as tasks. This draft is kept as the plan the work began from; where the two differ, the tracker holds the
current plan.

Draft 2, 2026-11-15 (evening). Written from [`overview.md`](overview.md), which is not edited, and from two research
reports that hold the evidence, the sources and what stays unverified:

- [the first report](reports/Driving%20simulator%20overview%20research.md), on every point of the overview;
- [the second report](reports/Driving%20simulator%20audience%20and%20architecture.md), on the owner's answers to
  draft 1. Its Part 3 lists what changed and Part 4 the experiments.

**What changed since draft 1:** the product is now a trainer for the driving-licence exam; the first world is one
designed city, not three to five real ones; the engine is chosen; the simulation is a server written in Rust; and
building has started, on macOS.

## In short

The first release is **one designed city and a manoeuvre ground, with one country's driving test and a fault engine
that is correct and explains every fault**. It is sold as practice, never as a way to pass.

Three moves stay from draft 1:

1. A narrow first release.
2. Measurements before large builds: twelve experiments (second report, Part 4).
3. The valuable part kept apart from the engine: the checked exam and rule data per country, and the simulation that
   judges a drive against it.

## What is settled (the owner, 2026-11-15)

- The name is "Driving Simulator" (a working name; whether it can be protected and found is a question for later).
- The engine is Godot, with the Rust bindings gdext.
- The application is client and server from the start, and the server is written in Rust. Central servers for global
  statistics and multiplayer are a separate kind, run by the studio.
- The first target platform is macOS.
- The weakest phone to support is what 200 dollars buys from Xiaomi or Samsung today.
- For real places, playability comes before exact replication.
- The players: people preparing for a licence, people practising parking, people interested in taxi or delivery work.
- Heavy assets go to Git LFS (from the overview).
- The time given to the game is not fixed, so every stop rule below names a measurement, not a date.

## What the plan assumes (yours to confirm)

| No. | Assumption | Where it comes from | If you say no |
|---|---|---|---|
| A1 | Learners first. Modes of the first release: practice with explained faults, a mock exam with locked settings, parking and manoeuvre drills, hazard practice. Taxi and delivery come later, on the same rule engine. | Second report, point 8 | The game work of stage 3 |
| A2 | The floor is written as benchmark numbers of a $200 phone, and two such phones are bought for measuring. The Poco F6 has about eight times the graphics speed of that class (the research note's arithmetic), so none of your devices is a floor device. | Point 3 | Every pass line of stage 1 |
| A3 | The web version is a free demo for computer browsers. In a browser the simulation runs as a background worker, without the Rust bindings. Phone browsers are measured, not promised. | Point 6; decision E | Experiment 2, and stage 4 |
| A4 | After macOS the working order is Windows, the web demo, Steam, then phones. It is decided for good at the end of stage 1. | Decision D | Stages 6 and 7 swap |
| A5 | The first world is a mix: one designed city and a manoeuvre ground, drawn by hand in the map's own data format from an empty file; corrected real exam-route districts later, through the same pipeline. **You wrote "maybe": this needs your yes.** | Point 7; decision A | Stages 2 and 3 return to real cities, with the map-licence question |
| A6 | A city's traffic is simulated once, offline, when its pack is built. The pack carries statistics per road and the signal plans. While playing, vehicles are simulated exactly within 120 to 400 metres of the player. For the designed city, traffic, weather and habits are borrowed from one named real place per country and labelled as such. | Point 5; decision C | The traffic design, and the pack |
| A7 | Git LFS holds hand-made assets. Generated packs live in plain file storage outside the repository. The hand-drawn city file is a source and lives in the repository. | First report, decision 14 | The repository grows with every rebuilt pack |
| A8 | The launch languages follow the first exam country, plus English. | Second report's reading | Translation cost |
| A9 | The simulation is a Rust library with no Godot dependency, behind a message interface. The bindings are a thin bridge. | Point 2; point 6 | The engine becomes hard to leave, and phones and the web depend on the bindings |
| A10 | The game claims practice. It never claims a pass, saved lessons or hours that count toward a licence. | Point 8; decision J | A legal and trust risk |

## The first release

**In:**

- One designed city and a manoeuvre ground.
- One country's rules, signs and exam scoring, with every fault shown with its place and reason.
- Practice, a mock exam, parking and manoeuvre drills, hazard practice.
- Looking, mirror and shoulder checks as inputs.
- A sedan, an estate car and a bus to drive, with invented makes; cars, vans, trucks, buses and pedestrians around.
- Keyboard and mouse, gamepad, a steering wheel as plain input; views from the driver's seat, from behind and from above.
- Traffic lights from generated plans, weather and seasons, random events, replays that can be taken over.
- Simple damage, a small sound synthesiser, own or openly licensed music, one account.

**Not in, and said so:** real districts, official exam questions or clips, taxi and delivery careers, any claim about
passing or saving lessons, multiplayer, VR, force feedback, bending bodywork, trams, cyclists and motorcycles, phone
browsers as a supported platform, an edition for driving schools.

## The stages

No sizes are given. No research note estimates effort, and the cost of drawing a city by hand is unknown until one
district has been drawn and timed (experiment 8). The plan is sized after stage 1.

| Stage | Ends with |
|---|---|
| 0. Set up and decide | The project is in the tracker; the first exam country and the mix are decided |
| 1. First slice, and measure | A car you can drive on macOS; the twelve experiments have numbers |
| 2. One district | One hand-drawn district of about one square kilometre and the manoeuvre ground, with the first country's fault engine |
| 3. One city | The whole designed city in district tiles; the exam mode complete for the first country |
| 4. Public demo | The free web demo and the Steam page are public; real learners have tried it; wishlists are counted |
| 5. Second country, real districts, accounts | A second country's rules on the same city; the first real exam-route districts; the account server |
| 6 and 7. Steam release, and phones | Their order follows decision D |
| 8. Growth | Country exam packs and real districts; then wheels with force feedback, VR, multiplayer, the taxi and delivery career |

### Stage 1. First slice, and measure

**The first slice is being built now** (your word of 2026-11-15), in this order:

1. The simulation server in Rust: a fixed clock, a state that can be saved and restored, one seeded random source.
2. A first car model, with its parameters in a data file and tests for standing still, accelerating, braking and cornering.
3. The messages between client and server, and a way to run the simulation without a screen.
4. The Godot client on macOS: a training ground with parking bays, a simple car, three views, keyboard and gamepad.
5. Replays that can be taken over at any moment.
6. A first parking exercise.

**The twelve experiments** (second report, Part 4, with what each measures and its pass line):

1. The bridge on every device: Windows, macOS, the iPhone 17, the iPad, the Poco F6 and a floor phone.
2. The web worker, beside the bindings' own web build.
3. The fixed step on a floor phone, with one car and with 100 to 2,000 vehicles.
4. A whole frame for 30 minutes on two phone classes.
5. Save, restore and take over on every kind of device.
6. The traffic rings on scripted routes.
7. The offline traffic run for one district.
8. One hand-drawn district and the manoeuvre ground, timed per kilometre of road.
9. Protocol and checker: old client against new host, and a drive run again without a screen.
10. The fault engine against one country's published test.
11. Learners try the district.
12. Licence and store dry run.

Experiments 1 and 12 come first, because they can change the approach. Experiment 8 needs no engine.

**Ends when** the bridge runs on every device or a fall-back is chosen per platform, the floor numbers are measured,
and one district has been drawn and timed.

**Stop or cut:** if the bindings fail on a platform, that platform gets a fall-back bridge. If the web experiment
fails, the web becomes a reduced demo or waits.

### Stages 2 to 4

- **2.** The smallest slice that exercises every risky link, now on the hand-drawn district: lights, minimal traffic
  and pedestrians, the first country's fault engine with its penalty table, a replay that can be taken over.
  **Ends when** it holds the pass lines on the floor phone and recorded drives raise exactly the faults they should.
- **3.** The whole designed city, 40 to 80 km of road by the research note's own estimate, with the look computed
  when the pack is built; all car controls; sound; weather; the exam mode complete. **Ends when** a native reviewer has
  checked the rule data and a full mock exam works across the city.
- **4.** The public demo. **Ends when** real learners have tried it and the wishlist count is known. You set the
  wishlist line before the demo opens; below it, no further content is built until the reason is understood.

## Ground rules, kept from the first line of code

- **One clock.** The simulation advances in fixed steps, its whole state can be saved and restored, and every random
  number comes from a seeded source.
- **The simulation apart.** It is a Rust library with no Godot dependency behind a message interface. Every snapshot
  and replay carries the simulation's build number; a replay is valid for the build that recorded it.
- **Every number has a source.** Each value shipped carries its source, licence, date and a quality grade.
- **Licences.** Code inside the game is MIT, BSD, Apache 2.0 or zlib, plus gdext under the Mozilla Public License 2.0,
  whose files are never modified. The whole dependency tree is audited, and the AI agents get the same list.
- **No real map data in the designed city's file.** It starts empty, so the map's licence does not reach it.
- **A vehicle's existence never depends on a device setting.** Settings change how much is simulated, never who is there.
- **Scored drives lock the settings that could change a result**, and record them.
- **No claim of passing or savings**, in the game or in any store text.
- **Done means measured.** A stage ends with tests and measurements.

## Decisions and when they are due

Letters are the second report's (Part 3); numbers are the first report's (Part 5).

| When | Decisions | Whose |
|---|---|---|
| Now | A the first world (the mix); B the first exam country | Yours |
| Now | H the protocol's rules; the first report's 5 to 8 (the ground rules, the replay, the car model) | Technical; being built as recommended, reviewed by the external reviewer; you may veto |
| End of stage 1 | D the platform order; E the web build; F the Apple floor; 14 where heavy files live | Yours, on the measurements |
| Before the traffic code | C the borrowed place for weather, traffic and habits; G the player's settings and what a scored drive locks | Yours |
| Before exam content | I official exam material (own questions first); 15 what yellow and red points mean | Yours |
| Before stage 3 | K taxi and delivery (later, as a career); 17 car names and shapes; 18 music; 19 damage | Yours |
| Before the store pages | J what the game may claim; L what a paid add-on is; O the name; 20 to 24 price, accounts, languages, shops | Yours |
| Before stage 5 | M the central server's scope; N global statistics | Yours |
| When the first real district is planned | 10 how map-derived data is licensed inside packs, after a lawyer | Yours |

## How this lands in the repository and the tracker

1. **The folders, as now being built:** `crates/` (the Rust parts: the simulation, the messages, the server, the
   bridge), `game/` (the Godot project), `data/` (vehicles now; rules, signs and the city later), `docs/`. A
   `.gitignore` inside the folder keeps build output and Godot's cache out of every commit.
2. **Godot 4.7.2** is installed in a tools folder outside the repository. The shared development shell does not hold
   it, so the checks before a push can run the simulation's tests but not Godot's until that shell is extended.
3. **Not in the tracker yet.** One small task, as T-1562 was for Outsort, registers the project: the root task, the
   entry in `project/projects.yaml`, a check group, the page `docs/driving-simulator/README.md`, a first milestone and
   the first areas. Its edits to shared files go through the coordinating session. The work done before that is
   recorded in `PROGRESS.md` and `reviews/` in this folder, and becomes tasks afterwards.
4. **Proposed names,** with a prefix because names are shared across projects: milestones `sim-slice`, `sim-district`,
   `sim-city`, `sim-demo`, `sim-release`; areas `sim-core`, `sim-vehicles`, `sim-traffic`, `sim-rules`, `sim-world`,
   `sim-data`, `sim-game`, `sim-look`, `sim-platforms`, `sim-accounts`, `sim-market`.
5. **Git LFS needs a tooling task** before the first heavy asset: this repository's own pre-push hook stands where
   LFS's upload hook would go. GitHub includes 10 GiB of LFS storage and 10 GiB of download a month on Free and Pro.
6. **The folder is untracked.** The coordinating session leaves it out of its commit files until the project is
   registered.

## Risks to watch

Both reports list every risk with what reduces it (first report, Part 7; second report, Part 5). The ones this plan
is built around:

| Risk | Where the plan meets it |
|---|---|
| The Rust bindings are experimental on iPhone, Android and the web, by their own description | The simulation is plain Rust; experiment 1 on every device first; a fall-back bridge per platform; the worker on the web |
| The correctness of each country's exam rules is now the product | One country first; rules with their citations and dates; recorded drives as tests; a native reviewer |
| The cost of drawing a city by hand is unknown | Experiment 8 times one district before the city is planned |
| Speed on a $200 phone is unmeasured for every system | Two floor phones; experiments 3 and 4 |
| Claims about passing that the evidence does not support | Ground rule; decision J |
| Too many systems for one person, beside two other products | One city, one country, one platform first; the "not in" list; stop rules tied to measurements |
| Code written by AI agents that nobody can explain | Tests and measurements as the definition of done; an external review of every slice |

## What is needed from you now

1. **The first exam country.** The second report suggests the United Kingdom if driving on the left is accepted in
   the first release, otherwise Poland. That is the report's own reading: it could open the UK's official test pages,
   but not Germany's fault catalogue or Ukraine's pages, and it holds no market sizes.
2. **Yes or no to the mix** (A5): one designed city first, real districts later.
3. **Two phones of the $200 class** for measuring.
4. **Your yes to register the project in the tracker** with the first milestone `sim-slice` ("a car you can drive on
   macOS, built on the simulation server") and the areas above.
5. **After the weekly reset:** whether building continues on next week's usage.
6. Still open from the first report: its 24 wording proposals for the overview, to accept or reject by number.
