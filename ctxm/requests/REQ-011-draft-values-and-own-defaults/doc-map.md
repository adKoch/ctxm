# Doc map: REQ-011 (draft values and own-part defaults)

Made by the librarian, map batch `REQ-011-map`, 2026-11-20, against main at 4bd88205. Pages are under
`wiki/pages/`. "Current" means checked against the files the page covers.

## Requirement 1: values on a draft (a ctxm command sets and removes `[values]`)

### Pages
- `cli/draft-command/README.md`: the closest model. It lists the subcommands (`add`, `remove`, `add-file`,
  `remove-file`), all in `commands/draft/edit.rs`, with the same shape a value command needs: read the stored draft
  or `start_draft`, change it, store it with `compose_draft` + `write_all`. It also holds the words and tests
  (`cli_draft.rs`, `cli_draft_refusals.rs`). Current (reviewed 2026-11-19, no change to the draft commands since).
  Matters: a new subcommand is added here, and the page needs a line for it.
- `core/history/ctxm-folder/draft.md`: says `Draft.values` exists, is stored in `[values]` of `draft.toml`, and that
  `Draft::validate` checks value names with the template variable rule (`InvalidValue`). Current. Matters: the core
  already stores and validates values, so the new command needs no new storage; the page is where any new core call
  (set/remove a value) is described.
- `core/history/ctxm-folder/draft-preview.md`: `draft show` uses the draft's values instead of the history's ("the
  draft is the whole setup"). Current. Matters: the acceptance "draft show renders `wiki`" rests on it.
- `core/history/ctxm-folder/draft-apply.md`: applying a draft keeps the draft's values and drops a value the draft
  does not have; the lock holds them (`lock.md`, `[values]`). Current. Matters: "applying keeps the value in the lock".
- `core/rendering/README.md`: variable precedence (template defaults, joining template, then project values) and the
  name rule. Current. Matters: a value on the draft wins over the default.
- `cli/output-and-exit-codes/README.md`, `cli/apply-command/plans-and-questions.md`: dry run, plan identifier, exit
  codes that a command which changes the draft must follow (CLI rules 7-10). Read, not changed.
- User page `docs/cli.md` (not a wiki page): the draft commands table; the new command's line goes there.

### Missing
Nothing missing about today's project. One thing the pages lack and the work will create: why a value cannot be set
today (`--var` needs a template) is in `cli/apply-command/draft.md` flow step 1 only as "the draft holds the values".

### New spaces
- A subsection in `cli/draft-command/README.md` (modules: the value subcommand file next to `edit.rs`; its words
  and refusals: an invalid name, a value not set when removing). If `README.md` passes 600 words, split the
  edit commands into `cli/draft-command/edit.md`. It is about 560 words now, so expect to split.
- Porcelain: a record for the new edit goes in `cli/porcelain.md` (kinds and fixed words).

## Requirement 2: `ctxm apply --var` with the draft

### Pages
- `cli/apply-command/draft.md`: the closest model, and the page that states today's refusal ("`--var` `requires` a
  template, so clap refuses it without one (exit 1)"). Its Tests paragraph names the `--var` refusal in
  `cli_apply_draft_refusals.rs`. Current (2026-11-19). Matters: the flow step 1, the "Porcelain" and the tests lines
  change; the plan identifier of `apply --var` must be the one `draft show --porcelain` prints (one planning path).
  Open design point for the planner: whether `--var` here overrides the draft's values for this plan only or is
  written into the lock; the wiki cannot say, the request says "the same way applying a template does".
- `cli/apply-command/README.md`: flow of the template apply (`--var`, a later one wins) and its Planner. Current
  (reviewed 2026-11-18, older than draft.md; step 2 is still true). Matters: the model for how `--var` is read.
- `core/history/ctxm-folder/draft-apply.md` and `draft-preview.md`: the request that builds the draft plan
  (`plan_draft`, `preview_draft`) takes the draft's values; a `--var` value would need to reach it. Current.

### Missing
None.

### New spaces
None. Update the flow and tests lines of `cli/apply-command/draft.md`.

## Requirement 3: unapplying every template keeps an own part rendered from a template's default

### Pages
- `core/history/ctxm-folder/own-layer.md`: the closest model and the page that names today's limit: section "When no
  template is left (TSK-169)", bullet 1: "The layer is read and rendered once, with the project's values and the
  caller's `ProjectBuiltins`, no template variables: the library is not read. A rendered part naming a template's
  default the project has no value for fails as a render does (`UnapplyError::Plan`)." Current (reviewed 2026-11-19;
  `unapply/own.rs` unchanged). Matters: this bullet is what the work changes. Note the section says the library is
  not read; the fix needs the template defaults from somewhere that is not the library (the stored copies in
  `.ctxm/` or the lock), or a decision to read them. The wiki holds no answer; this is the planner's design point.
- `core/history/plans/unapply-plan/README.md` and `several.md`: what an unapply plan holds, "Everything" over several
  templates, the identifier (hashed `plain` only when present). Not read in full by this batch; they describe the
  plan the fix changes and will need a line. Matters: the "must not write anything the owner did not see" risk, so
  the plan must show the rendered part.
- `core/history/plans/unapply-restore.md`: how a `.` file is restored onto `plain`. Matters: the rendered text is
  what is restored.
- `core/rendering/README.md` and `core/rendering/sandbox.md`: the render context and the precedence of defaults;
  where a default is declared. Current.
- `cli/unapply-command/README.md` (flow step 3: "from `.ctxm/` alone ... The project's built-ins go with it for an
  own layer's parts (TSK-169)"). Reviewed 2026-11-18, current. Matters: the CLI side reads no library; its sentence
  is true only while the core does not need template defaults.
- `core/history/ctxm-folder/lock.md`: what the lock stores (values, templates, copies). Matters: whether a template's
  declared defaults are in `.ctxm/` at all. Not read in full; if they are not, this is the gap below.

### Missing
None about today's behaviour: the limit is documented (own-layer.md). The REL-v0.7.0-rc.1 record names it as known
limit (archive, not read here).

### New spaces
None expected. Update `own-layer.md` bullet 1 and the CLI unapply page's step 3 once the approach is chosen.

## Behaviours (glossary)
The glossary has none yet (`glossary/behaviours.md`: "(none yet)"). So nothing is "touched". Proposed names, with the
domains each crosses (domains are the code folders in `glossary/behaviours.md`):

| Proposed name | Meaning | Domains | Same as |
|---|---|---|---|
| set a draft's value | the user sets, or removes, a variable value on the project's draft and sees it in the preview | cli, core (`draft`) | new |
| apply the draft with a value | the user applies the draft with `--var`, reviewing a plan that uses the value | cli, core (`draft`, `apply`, `rendering`) | new; the existing "apply the draft" is not in the glossary, so none to reuse |
| unapply every template keeping an own part | the user takes every template out and an own part rendered from a template's default stays as rendered | cli, core (`unapply`, `rendering`) | new |

Names are proposals; the glossary is written after the owner approves the set (already approved: they will be
written when main tells the librarian in maintenance, or at the next batch if main says so now).

## Gaps and questions for the owner
- Gap: the wiki cannot say where a template's declared defaults can be read at unapply time without the library
  (own-layer.md says the library is not read). The planner must find it in the code (`unapply/own.rs`,
  `history/`); the docs will follow.
- Question: should `ctxm apply --var` on a draft change only this plan, or also be stored back in the draft? The
  request says "the same way applying a template does" (stored in the lock); the wiki's rule that the draft is the
  whole setup suggests the lock gets them and the draft file does not. Owner or planner to decide.
- Unverified: I did not read `unapply-plan/*`, `lock.md` or `docs/cli.md` in full; their "current" status is by their
  review dates (2026-11-18/19), not a line-by-line check.
