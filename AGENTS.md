# AGENTS.md — how to work in the Driving Simulator's repository

This repository holds the Driving Simulator: a driving game for people preparing for a driving test. Its code is
`driving-simulator/`, its pages are `docs/driving-simulator/`, and its tasks, decisions and spec are `project/`.

It was split out of the AwsmDB repository on 2026-12-19, on the owner's decision of 2026-12-16, so that
the AwsmDB repository can hold AwsmDB and Outsort alone. Nothing of the simulator was ever committed there, so no history was left behind: the
files moved, and the layout stayed as it was.

## How to work in this repository

The layout is the one the simulator had in the other checkout, so a path from one moved file to another leads
where it did. What was written as a full path into the other checkout does not: two old links in the check
data under `driving-simulator/local/checks/` are of that kind, and they point at nothing now.

| What | Where |
|---|---|
| the code: the Rust crates, the Godot project, the data | `driving-simulator/` |
| the pages, which are the source of truth for the current state | `docs/driving-simulator/` |
| the tasks, work logs, reviews, decisions and the spec | `project/` |
| the tracker's launcher | `project-tracker/track` |
| the development shell | `flake.nix`, `flake.lock` at the root |

Read, in this order: this file; `project-tracker/track system driving-simulator` (the project's system pages and
vocabulary); then `project-tracker/track context <task id>` for the task you take.

The tracker's tool and its manual live in the AwsmDB checkout beside this one, not here. `project-tracker/track` is a
launcher: it runs that tool with this repository's folder as its root, which it works out from its own place. It finds
the checkout as the folder `awsmdb` beside this one, or where `AWSMDB_CHECKOUT` points, and says so when the tool is
not there. So every command the pages and the work logs spell as `project-tracker/track …` works here as written.

For the web interface, run the tracker's server from that checkout with this repository as its root and a port of its
own (`TRACK_ROOT` and `TRACK_PORT`), so it does not take the other repository's.

## What does not exist here

- no push gate, no CI, no deploy, no feature flags, no database migrations;
- no `/track-*` skills and no agent settings, so none of the other checkout's refusals holds here by itself;
- no review scripts: `plan-review`, `external-review-round` and `decision-review` read the registry beside
  themselves, so they serve the other repository's registry only;
- no AwsmDB and no Outsort: their code, their pages and the shared rules the pages here cite stay there.

## The tracker's limits on this registry

The tracker expects an AwsmDB project in every registry it reads, so its check reports a small fixed set of findings
here until the tool is taught otherwise. Do not chase them.

- `project-tracker/track check --no-git` is the evidence, because it reads the pages from disk. It shows exactly two
  errors: `docs.overview` (the product overview page it looks for, `docs/product/README.md`, is not here) and one
  `docs.link` error on the documentation map, whose link to the product's glossary the map writes whatever the
  registry holds. Beside them about 172 warnings. All but one are the ones these tasks and pages had before the
  split: `docs.rule.untested` and `docs.rule.unverified` on the pages' rules, `area.paths` on tasks that list a file
  outside their area's paths, `evidence`, `review.external`, and one `decision.names`. The one that came with the
  split is `area.paths` on T-2084: the move put that task into the area `sim-platforms`, and the registry files it
  lists lie outside that area's paths.
- `project-tracker/track check` with git proves nothing about the links: with git the link check reads only the
  Markdown files git tracks, and nothing here is committed yet.

Numbering: tasks up to T-2330 and decisions up to D-0190 are history shared with the AwsmDB repository. From the
split on each repository counts on its own, so a later id names one thing here and another thing there. The task that
made the move is task 2331 of the AwsmDB repository; the decision behind it is decision 0191 there.

# Coding guidelines

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

## The rules that hold here too

- **A handoff before review.** `project-tracker/track log <id> --kind done "what, how verified, what was skipped"`,
  then `status=review`. The work log is `project/work/<id>.md`, separate from the task.
- **The owner approves.** No agent approves its own or another agent's work, and `parked` and `wont-fix` are the
  owner's words, never an agent's.
- **An agent never commits and never pushes.** The owner commits.
- **All work in the main checkout:** no git worktree, and no `git stash` that changes anything, since a stash can
  take the owner's or another session's uncommitted work.
- **No secret in any tracked file, work log, message or scratch file.** Write a variable's name, never its value, and
  print none: a transcript keeps everything printed.
- **The owner's `driving-simulator/overview.md` is never edited by an agent.**
- **Documentation is the source of truth for the current state.** After changing a feature, update its page under
  `docs/driving-simulator/` and record it (`project-tracker/track docs touch <id> tech <page>`); the check refuses
  `done` while a task's documentation is pending.
- **The same-commit rule:** the task file, the pages and the code go in one commit, whose message starts with the
  task id.
