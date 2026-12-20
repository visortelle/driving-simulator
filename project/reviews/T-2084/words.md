# The owner's words on the Driving Simulator

Copied unchanged from the owner's own messages as Claude Code recorded them, spelling included. Times are UTC. The
owner's words stand in block quotes. Where a message answered lines of a report or of the plan, each such line is
given first, after "On", as the owner quoted it. Nothing here is a summary: what the words do not say is not decided.

## 2026-11-15, the session that wrote the reports and the development plan

13:33Z

> I want to start to develop in game in this monorepo.
> Check, do we have everything, so it wouldn't compete with other projects in this repo?
> The reason why - I want to reuse the same tooling for project tracking.

14:29Z

> I wrote down the overview.md for the driving simulation game. Take a look on it, make appropriate research on each
> point and write down the structured development plan. Figure out what may be missing and suggest improvements where
> needed.

19:40Z, one message, in the owner's order. Each part answers the line of the first report or of the plan that stands
above it.

On "No phone, browser or VR benchmark exists for these driver models, so "cheap enough for hundreds of vehicles" is
reasoning, not a measurement.":

> Can we on phones run the same model, but with some relaxed params? Ideally these param would be configurable by
> user in settings.
>
> Also I think it would be good to implement the application in client-server manner from start. Both client and
> server in most cases would run on the same machine, but it would open possibilities for automation if we'd like to
> have such in future. I'm not sure what to do with mobile here, but probably it's possible too if we'd implement
> this server in rust. It would open new capabilities for the application.
> For global stats, some multiplayer capabilities it would be a separate type of server we'd run and control in
> centralized manner.

On "The game's name and a sentence or two for the tracker.":

> Driving Simulator. For sentence, make some short summary from the overview.md

On "How much of your week, and of the agents' budget, the game gets beside AwsmDB's preview and Outsort.":

> It's not fixed. I'll decide it over our progress.

On "Which test devices you have: an old Android phone, an iPhone 11 or older.":

> I have Poco F6 and iPhone 17. Also new iPad. We shouldn't target too old devices. Minimal target what is what is
> available on $200 phone for some xiaomi or samsung phone at this moment.

On "Your go to file the project root, the stage 1 tasks and the first decision briefs.":

> driving-simulator is the root dir for this project

On "Map: no open tool builds a city with lanes from OpenStreetMap by itself. In eight European city centres a median
of 43% of road length has a lane count, so the game needs its own offline pipeline.":

> We should do the best here. There is no need for full 1 to 1 replication. For the cities replication, playability
> is more important than 1 to 1 replication.

On "Traffic lights and traffic: real signal timings are published nowhere, and traffic data a game may ship exists
for only a few places. Both have to be generated. Weather history is free to use commercially.":

> Then we should pregenerate multiple traffic light versions for all the combinations of weather and days. I'm also
> not sure, should we simulate the whole city traffic. I suppose it would be to costly for CPU and it's better to
> simulate it let's say in 1 square kilometer from the player or something like it. Or maybe it's possible and not
> costly to simulate the whole city traffic in more high-level manner (lower detalization), and best detalization
> around the player. Find the best solution here.

On "Engine: no verdict yet.":

> I prefer godot for the license. Also I'd like to use godot to rust bindings. They are published here:
> https://github.com/godot-rust/gdext

On "Competition: a browser rival, Roadarium, already offers driving in 119 map-built cities.":

> I actually looking on all of these map-built cities and think, maybe it would be better if we'd build and one own
> city. But make it really good detailed and interesting to drive. The map-built cities look to generic and boring.

On "Who plays the game and what they do in it.":

> - Those who wan't to get a driver license and practice.
> - Those who would like to work as taxi or delivery. Maybe we could make an uber driver or taxi mode.
> - Those who would like to practice parking.
> - Make a research on what people in internet want from such real driving simulators. My point is that should be
>   useful and help in real world driving license exams.

21:37Z

> After you'll finish with the report. Start building the game. The first target platform is macos. Ask Opus 5.5 max
> to do it with codex astra max cross-review. Work till reach 100% usage.

## 2026-11-16

16:04Z, after the weekly reset, on whether building goes on:

> Proceed

## 2026-12-06, the session that registers the project

After the state of the build was reported:

> It seem something works, but not everything.
> Could you implement some GUI which displays all the elements we use. I meen speedometer, tahometer (if we need it),
> currently selected gear, maybe something else.

After the instrument cluster was built:

> I like what we have now and going to continue the work.
> I see that the current driving-simulator dir takes 8.5GB.
> Analyze what takes how much space. I'm ok with storing code in the repository, but I'd like to have some analysis
> of assets first.

After the analysis (210 text files, 3 MB, no binary asset; 8.5 GB of build cache that git never takes):

> Good. I'm going to contnue the work on dirving simulator. Plan the work and write it down to a tracker as a
> separate project with an own milestone, tasks root, etc.

While the plan was being written, on the first lines of the brief about the first exam country ("The game rehearses
one country's practical driving test first: its rules and signs, its fault categories and its pass mark. Which
country has been open since November."):

> Correct, but we should think from start how to adapt it to different rules, city and traffic characteristics, etc.
> I mean without rewriting the whole game. It should be relatively easy to add a new Country or City

To the coordinating session, the same day, on whether the folder is tracked from the next commit on (as that session
relayed it):

> yes, track it

## The owner's own file

`driving-simulator/overview.md` is the owner's overview of the game, written by hand on 2026-11-15 and never edited
by an agent. It is the source for what the game is: its platforms, its graphics and sound, its controls, its real
world integration and its open product questions.
