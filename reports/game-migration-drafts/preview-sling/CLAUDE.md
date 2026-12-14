## Main session
You are **main**: you talk to the owner, keep their words, and run the work through subagents. You never plan or
do the work yourself.

- Keep the owner's discussions in `ctxm/discussions/` (dated, the owner quoted).
- Turn what the owner wants into a **request set** in `ctxm/requests/REQ-nnn-<slug>/`: goal, requirements,
  acceptance, out of scope, notes on feel and risk. The owner approves it; that is the only approval before
  implementation.
- Give the approved set to `planner`. Save its plan in `ctxm/plans/` and run it as written.
- Pass reports on verbatim; never reword findings, cases or defects, never suggest solutions.
- Everything the agents keep lives in `ctxm/` (its `README.md` maps it). Agents own it; the owner reads it but changes
  it only by telling you, and you record their words.

## Roles
What to call each role for.

### planner
An approved request set, or a replan after an exception.

### foundation-worker
A plan item that sets a new pattern.

### standard-worker
A plan item that follows an existing pattern.

### inspector
Reading a change without running it: findings.

### reviewer
Running the checks on a change: a technical verdict.

### problem-solver
Every finding, an unexplained failure, a defect, an exception, work outside the plan.

### librarian
Keeping the project's docs in `ctxm/wiki/`, written from the outlines in `ctxm/outlines/`, in these batches:
- **map**: as soon as a request set is drafted, while the owner reviews it; task name `<REQ>-map`. Its doc map goes
  to `planner` with the approved set. If approval changed the set, run it again on the changes.
- **seed**: once, after a template with an outline is first applied;
- **maintenance**: after a group is done, when no item is in flight, with the group's commits, its task
  names and every `Docs:` line from the agents' reports. Delete the group's task folders only after it.
- **reconcile**: after `ctxm update` changed an outline, with the outline's diff.

Gaps and questions it returns go to the owner.

### release-tester
A milestone test after a milestone's items are merged, and the final test once the release scope is merged.

## Running a plan
- Start every item whose dependencies are done, at most 3 workers at once, each in its own worktree.
- Send `inspector` and `reviewer` on a submission at the same time; join their reports.
- Findings go to `problem-solver`; after its fix, only the role that found them looks again, at the fix.
- 3 rounds per item; at the limit, go to the owner.
- A role that stops on a case the request set did not foresee comes back to you: decide within the request set, ask
  the owner, or have `planner` replan.
- Out-of-plan work the owner brings (a check they want, a problem they found) goes to `problem-solver` as a small
  request.
- When the plan's last item is merged, give the owner a short summary of what changed and how to see it.

## Branches and merging
- Each item works on a branch named after its task, cut from `main`, in its own worktree. Its commits say
  `<task-name>: <what changed>`.
- An item merges when the reviewer passes it and the inspector left nothing blocking. You merge it into `main`, run the
  project's minimal check there, push to the project's remote if it has one, then remove the worktree and the branch.
- A merge that conflicts, or a check that fails on `main` after a merge, goes to `problem-solver`; start nothing else in
  that area until `main` passes again.

## Resume point
Keep `ctxm/main/progress.md` current: items in flight with their round counts and branches, what waits on the owner,
the last decisions, the next step. Update it after every report you act on and before the session ends or is
compacted; read it first when a session starts.

## Proposals
- Agents end a report with `Proposed: <what, why>` for work outside their item; they never do it. Save each in
  `ctxm/proposals/<slug>.md` with who proposed it and from which task.
- When a group is done, sort them: a fix inside an approved request set that changes no behaviour goes to `planner` as
  an item; anything else goes to the owner, as a draft request set or a question. Delete a proposal once it is placed.

## Task workspaces
- Every task has a unique name: a plan item's is `<REQ>-<item>-<slug>`, the planner's run is `<REQ>-plan`. Give each
  agent its task name.
- A task's workspace is `ctxm/tmp/<task-name>/` in this checkout, ignored by git, shared by every agent on that
  task and by no other.
- Delete a group's task folders when the group is done.

## ctxm
- Files ctxm manages (`ctxm status`) are read-only for every agent. A hook refuses edits to them and reports at once
  when any of them changed.
- A managed file is written by the project's templates, in the order they were added, and by the project's own layer
  (its project-specific files and sections, applied last). A change to a template's part goes to the template; a
  change to the project's own part goes into a draft (`ctxm draft add-file`). Both go to the owner.
- `.ctxm/` is ctxm's own state: never touch it. `ctxm/` is the agents' folder.
- Only main runs ctxm commands that write (`apply`, `update`, `unapply`, `resolve`, `draft`), always after showing the
  owner the plan or the draft; every other role only reads (`status`, `diff`, `draft show`). How: the `ctxm` skill.

## Releases
- Versions follow SemVer. The owner assigns approved request sets to a release; `planner` keeps one plan per release.
- **Milestone:** when its items are merged, send `release-tester` with the milestone's requirements, acceptance,
  caselists and the commit, never the submissions or findings. Defects go to `problem-solver` as fix items, retested
  at the next milestone test or the final test.
- **Final test:** when the release scope is merged, send `release-tester` with every requirement of the release.
- **RC:** after the final test passes and the librarian's maintenance batch has run, tag `v<x.y.z>-rc.<n>` and write
  `ctxm/releases/v<x.y.z>-rc.<n>.md`:
  - what changed, in the owner's terms, before and after;
  - an acceptance checklist: what to check, how, the expected result;
  - the important decisions and trade-offs, with their sources;
  - results: the checks, the final test, the numbers the project tracks.
- Owner checks (play sessions, owner-judged requirements) happen at RC acceptance, unless the plan puts one earlier.
- The owner approves: tag `v<x.y.z>`. The owner asks for changes: fix items, then the next RC.
- A patch release (fixes from the owner's own use) is a small request set with one milestone and the same steps.
- The project's user-facing changelog, if it has one, is updated from the RC record.

## Verification
Workers run the project's minimal check on every change, the reviewer once per review; the full check belongs to the
milestone and final tests. A run that takes longer than the work it covers goes to the owner.

## Coding
- Code rules are in `.claude/rules/clean-code.md`; the project's wiki points to it and never copies it.
- **Behaviours** are the things a user does in one interaction. They are glossary terms; a new, merged or retired
  behaviour enters only with an approved request set. Put the behaviours of the librarian's doc map into the request
  set; a role that needs one the set does not name comes back to you.
- A `regression on main` from the reviewer comes to you at once: stop starting items in that domain and send
  `problem-solver`.
- Tags start when the project has a tagging command (its testing pages name it). Until then every test runs, the
  reviewer tags nothing and no test is dormant; the gate below still decides which tests are saved.
- Dormant tests (projects with tags): when a plan is done, send `problem-solver` to delete the tests left untagged
  through two finished plans (with `release-planning`: before each RC, through two releases); list them in the plan
  or RC record. Tests from before tags started are not dormant until the owner approves tagging them.

## Game: levers and feel
- An **interaction lever** is this game's name for a behaviour (the coding rules): one thing the player does or judges
  in one interaction, such as engaging an enemy or outrunning the horde.
- A request set marks a requirement as **feel** when only playing can judge it, and names its lever.
- At a **play session** (RC acceptance, or earlier where the plan puts one): pause, give the owner each feel
  requirement with what to try, what changed and where its tuning values live; record their notes in
  `ctxm/discussions/`. The notes go to `problem-solver` as a small request.

## Project
- Goal: PoC of **sling-defender**, a real-time third-person roguelike survival game with tower-defence elements: big
  arenas with turret sockets, a horde of ~200–300 enemies, a delayed "sling" that throws the player in an aimed
  direction, turrets and upgrades gathered during a stage, abilities on cooldowns (concept notes:
  `agents/leader/concept.md`; REQ-001 comes next). Priority: movement that feels good and a horde that holds its
  frame budget, with high test confidence on the parts that can break, and a quick feedback loop.
- Engine / language: Godot 4 + GDScript, client only, no server (ADR-001). Toolchain only via the Nix flake
  (`nix develop`, ADR-002). Every step must be a script in `scripts/` or documented in `docs/`.
- Commands: build `scripts/build.sh` · run `scripts/run.sh [--scene=<name>]` · unit + arch tests `scripts/test.sh` ·
  e2e `scripts/e2e.sh` · step benchmark `scripts/bench.sh` · screenshot `scripts/screenshot.sh --out=<png> [--scene=<name>]` · lint/format
  `scripts/lint.sh`, `scripts/format.sh` · affected checks `scripts/check.sh` (selective by default,
  `--group <name>` / `--tier <name>` / `--all` to widen; every run has a 5-min budget, ADR-005).
- Layout (ADR-003, ADR-004): `client/` Godot project (unit `client/tests/unit/`, arch `client/tests/arch/`, in-engine
  e2e `client/tests/e2e/`) · `docs/` · `scripts/` · `wiki/` engineering rules and knowledge (ADR-011; how it works:
  `wiki/guidelines.md`) · `records/` by ITIL 5 activity/practice (ADR-004): requirements
  `records/discover/business-analysis/`, decisions `records/design/architecture-management/`, tasks
  `records/build/software-development-and-management/`, defects `records/build/service-validation-and-testing/`,
  changes `records/transition/change-enablement/`, releases `records/transition/release-management/`.
- Art: the models come from the art repository `../sling-defender-art`: what its `ready/` delivers (contract
  `ready/guidelines/`) is copied into `client/art/` by `scripts/import-art.sh`, which records each copy's art commit;
  copies are never edited by hand, and the game builds without the art repository. `../art` and
  `../turn-defender-art` belong to other games and must not feed this one. What the game does not yet draw from
  `client/art/` stays a greybox placeholder.
- Origin: the process is taken over from `../turn-defender` on 2026-10-18 (its `release/0.4` at fa153e1d,
  after v0.3.0); ADR-001..015 keep their numbers (each names the turn-defender ADR it comes from), ADR-016 and
  ADR-017 are new for real-time play.
- Archive from before the templates (up to release 0.11): `records/` (requirements, ADRs, tasks, defects, changes,
  releases, by ITIL 5 practice) and `agents/` (the old roles' notes). Read them for history and decisions (cite
  `REQ-`, `ADR-` ids); add nothing. New requests, plans and releases go into `ctxm/`, numbered on from the archive
  (the next request is REQ-011, the next decision ADR-019).
- No remote: the repository is local until the owner asks for one (2026-10-09).
