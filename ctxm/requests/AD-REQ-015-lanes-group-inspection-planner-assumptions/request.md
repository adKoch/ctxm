# AD-REQ-015: small and big items, group inspection, a planner that assumes and decides

Recorded after the fact (2026-11-30): the work was done in a session outside this project, directly in
`~/projects/ctxm-templates`, without a request set. This record puts it in the AD-REQ sequence.

Owner, 2026-11-30:
> we also introduced another way of working where there are potentially requests that could be executed directly.
> This is for small items that do not require planned work and waste tokens if done via plan and agent separation.
> We need to introduce a mode to workflow where something is a big item that requires a release or is a small item
> to be directly done, potentially as a smallfix. Would it also make sense to run inspector on milestone instead of
> after task?
> I also noticed that even though planner is used for complex topics it asks quite trivial and small questions. We
> should change it to ask about any assumptions to make upfront and then try to perform decisions on it's own unless
> they have very big impact. Afterwards if it implemented something it was really unsure about it should report it
> when the plan is finished and ready for results to be presented.

Then, on the result: "Commit and cascade".

Lane: **direct** in effect (the owner described the change and approved the result); by its size and the behaviour
it changes it would have been a full-lane request.

## Goal
Small work runs without a plan; inspection costs less without losing it where mistakes spread; the planner stops
asking small questions and the owner sees the unsure decisions once, with the results.

## Done when
- **Lanes:** the direct lane takes a small item, now including a **smallfix** (brings back a behaviour an approved
  request set already specifies); main proposes direct whenever an item fits. With releases: a big item joins a
  release plan; a small item merges to `main`, ships with the next RC (listed in its record) or, when needed sooner,
  as a patch release without a plan.
- **Inspection:** `inspect: item` (inspector with the reviewer, before merge) for foundation items, `boundary: yes`
  items and items others build on before the group ends; every other item is reviewed alone and inspected once per
  group (with releases: before the milestone test, writing the caselist). Group findings: blocking → one fix item for
  `problem-solver`, nits → proposals. An item merges on the reviewer's pass (and the inspector's, when inspected
  alone).
- **Planner:** writes open points under `## Assumptions` (shown to the owner once, before work starts); asks only
  about decisions with big impact (expensive to reverse, or changing what the owner sees beyond the set), all at
  once with its own pick; decides the rest, easiest to reverse first, logged under `## Decisions`, `unsure` marked.
- **Unsure reporting:** workers and `problem-solver` end reports with `Unsure: <chosen> over <alternative>, why`;
  main logs them; the owner sees every `unsure` entry at the end (plan summary, or the RC record).

## Done
In `~/projects/ctxm-templates` (not pushed):
- `a714a59 Workflow: small and big item lanes with smallfixes, group inspection, planner assumes upfront and logs
  unsure decisions`: agents-base (`CLAUDE.md`, `ctxm/planner-guide.md`, planner, inspector, reviewer,
  foundation-worker, standard-worker, problem-solver), release-planning (`CLAUDE.md`, `ctxm/planner-guide.md`),
  network-security (`CLAUDE.md`: a boundary item is inspected alone).
- Releases (with AD-REQ-014): agents-base@0.3.0 (77bdc5c); agents-metawork@0.1.2; coding@0.1.2;
  release-planning@0.2.0; rust, cli, multi-component, web-ui@0.1.2; network-security@0.2.0; godot@0.1.1 (365675a);
  game-code@0.1.1 (80da4b4). Each link change has its own `<t>: follow the latest <dep>` commit.
- Applied to sling-defender (9db689c2) and turn-defender (2696dfd3): game-code@0.1.1, nix@0.1.0.

## Left
- The store is 23 commits ahead of origin; the tags above are local. Pushing waits on the owner.
- This project (context-manager) is still on release-planning@0.1.1, network-security@0.1.1 and the 0.1.1 domain
  templates: an update brings AD-REQ-014 and AD-REQ-015 here.
- agents-base still links `ctxm@0.1.0` (AD-REQ-013).
