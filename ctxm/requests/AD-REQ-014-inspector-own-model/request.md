# AD-REQ-014: the inspector gets its own model and effort

Recorded after the fact (2026-11-30): the work was done in a session outside this project, directly in
`~/projects/ctxm-templates`, without a request set. This record puts it in the AD-REQ sequence.

Owner, 2026-11-30: "We ran into an issue where we potentially run into running out of fable before running out of
other usages", then, offered a separate inspector model defaulting to Opus: "Yes, split inspector".

Lane: **direct** (owner's words above). It changes which model one role runs on; no workflow step changes.

## Why
Two roles ran on `model_foundation` (Fable 5.2, effort high): foundation-worker, on the rare pattern items, and the
inspector, on every submission that touches code and every fix round. Fable use grew with submissions, so Fable ran
out before the other models.

## Goal
Fable is spent on foundation items only; the inspector runs on Opus by default and a project can still choose.

## Done when
- agents-base has `model_inspector` (default `claude-opus-5-5`) and `effort_inspector` (default `high`).
- `inspector.md` uses them instead of `model_foundation` / `effort_foundation`.
- agents-base's description names the two variables.

## Done
In `~/projects/ctxm-templates` (not pushed, see AD-REQ-015):
- `05eb0bd agents-base: inspector gets its own model and effort (model_inspector, effort_inspector), Opus by default`.
- Released together with AD-REQ-015 in `agents-base@0.3.0` (77bdc5c) and the chain (see AD-REQ-015).
- Applied to sling-defender and turn-defender (game-code@0.1.1): their `inspector.md` reads `model: claude-opus-5-5`.

## Out of scope
- Changing foundation-worker's model.
