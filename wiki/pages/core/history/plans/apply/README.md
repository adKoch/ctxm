---
covers: [crates/core/src/apply/**]
reviewed: 2026-12-13
---
# Planning an apply

Built in TSK-014 (ADR-008, ADR-014 §3). `plan_applying_to(library, project, &PinnedApply)` works out everything a
template does to a project and writes nothing: the project port is only read (`&dyn ProjectFiles`). The caller
shows the plan, then runs `ProjectFiles::write_all(plan.write_plan())`. It reads the template at the pin it
chooses (`pins.md`): `First` holds the plan of a project's first template, as this page describes it, `Added` a
template joining others (`../update/whole.md`). The core tests plan through `plan_applying_at_any_commit` and
`plan_first_at_any_commit` (`library/tests/apply_at_commit.rs`): they pin to the request's commit, which opens as the
content the test holds.

## Input
`ApplyRequest { template, source, commit, values, project }`. `source` and `commit` are the pin the caller opened the
library at (the port has no commit); they go into the history as given. `values` are the project values.

## Steps, in order
1. **Refusals first.** A lock listing this template gives `ApplyError::AlreadyApplied` (its text points to
   `ctxm update`); a project with other templates is planned as an addition (`../update/whole.md`). A
   value name a fragment could not reach is `History(InvalidValue)`.
2. **Flatten and render targets** (`../../../library/templates/flattening.md`,
   `../../../library/templates/target-rendering.md`). In `format = 2`, every `entry.target` is rendered through the
   strict MiniJinja sandbox (`fragments::render_targets`) regardless of `entry.render` before `check_relative`,
   `.ctxm/` exclusion (`check_target_path`), directory-fragment expansion, code-running marks, and target grouping. A
   directory fragment becomes one fragment per file below it, the target being the rendered entry's target plus the
   file's path inside the directory, re-checked with `check_target_path` (`check_relative` + `.ctxm/` exclusion). Each
   file's executable flag comes from `LibraryStore::is_executable`.
3. **Render** all opted-in fragments with `RenderContext::new(defaults, values, built-ins)`; any failure is
   `ApplyError::Render` with every failing fragment and no content (`../../../rendering/README.md`); a variable with no
   default and no value is the strict "undefined value" error.
4. **Combine per target**, targets in order of first appearance, fragments in template order. A target that does
   not exist gets its first fragment's bytes as they are, after `combine` onto an empty file checked its merge type.
   The handler comes from the extension, case ignored: `.md`/`.markdown` Markdown, `.toml` TOML, else plain text
   when both sides are UTF-8, whole-file otherwise. `HandlerError` (a merge type the handler lacks) refuses the plan.
5. **History and write plan** via `compose_save` (`../../project-files/README.md`): its refusals (a target inside
   `.ctxm/`, two targets that are one file ignoring case) are `ApplyError::History`; a target the port cannot read
   (symlink, folder) is `ApplyError::Project`. An existing target's flag is recorded (`../original-flag.md`).
   During `update`, `Writers::read` (`crates/core/src/update/writers.rs`) also renders format-2 targets with the
   active `RenderContext` so `ManagedFile.templates` matches rendered paths.

## What a planned file says
The change, merge type, executable flag and code-running marks of each planned file: `planned-file.md`.

## The identifier
`ApplyPlan::id` is a hex SHA-256 of the whole plan: `identifier.md`.

## The clash warning
`ApplyPlan::clashes()` names the versions of one template the apply reads together, found from the templates it
flattened; the identifier does not cover it (`../update/clashes.md`).

## Tests and update
Tests: `crates/core/src/apply/tests/`, over the shared in-memory doubles (`../../../../testing/tiers.md`). The update
(`../update/README.md`) reuses the fragments, targets, identity and code-mark modules; an apply's rendered copy equals
what went on disk, so it is the update's merge base.

## Pages here
| Item | What it covers |
|---|---|
| `planned-file.md` | What a planned file says: change, merge type, executable flag, code-running marks |
| `attribution.md` | Line marks: which template, the own layer or the file before each planned line comes from |
| `identifier.md` | How the apply plan identifier is built |
| `pins.md` | The pin a template is applied or drafted at: latest, a version or a commit; a never-released template; a draft's pins |
