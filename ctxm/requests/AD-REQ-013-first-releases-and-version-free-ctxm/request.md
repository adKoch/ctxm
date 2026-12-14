# AD-REQ-013: first releases of godot and game-code; ctxm's version out of the ctxm template

Recorded after the fact (2026-11-30): the work was done in a session outside this project, directly in
`~/projects/ctxm-templates`, without a request set. This record puts it in the AD-REQ sequence.

Owner, 2026-11-30: "we are using ctxm 0.8 now. Are there any unversioned templates?", then "release both and update
references to omit version so that they are not outdated quickly", then "Yes, release 0.2.0", and on moving
agents-base's link to ctxm@0.2.0 and re-releasing the chain: "Leave as is".

Lane: **direct** (owner's words above). It adds or changes no behaviour, crosses no trust boundary, adds no
dependency; one session did it.

## Goal
Every template in the store has a released version, and the ctxm template no longer names a ctxm version that goes
stale with each ctxm release.

## Done when
- godot and game-code are released at 0.1.0; their links pin released versions.
- The ctxm template's description and its skill name no ctxm version.
- ctxm is released at 0.2.0 with that text.
- agents-base keeps linking `ctxm@0.1.0` (owner: "Leave as is").

## Done
In `~/projects/ctxm-templates` (not pushed, see AD-REQ-015):
- `a5afac5 Release godot@0.1.0` (link `coding@0.1.0` pinned by the release).
- `7c71b09 Release game-code@0.1.0` (links `release-planning@0.1.0`, `godot@0.1.0` pinned by the release).
- `389b8f2 ctxm: drop the ctxm version from the description and skill`: `local/templates/ctxm/template.toml`
  ("Using ctxm 0.7 in a project" → "Using ctxm in a project"), `local/fragments/ctxm/.claude/skills/ctxm/SKILL.md`
  ("This skill describes ctxm 0.7 or later." removed).
- `bd70938 Release ctxm@0.2.0`.

## Found on the way
- `ctxm template release` compares committed files only: the uncommitted edits had to be committed first (same
  behaviour as D1, proposal `release-warns-uncommitted-fragments`).
- agents-base still links `ctxm@0.1.0`, so a project reaching ctxm only through agents-base keeps the "0.7" text.

## Out of scope
- Moving agents-base's link to `ctxm@0.2.0` and the chain above it (owner: "Leave as is").
