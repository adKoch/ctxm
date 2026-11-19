---
release: v0.7.0-rc.1
plan: records/transition/release-management/v0.7-plan.md
requirement: REQ-009 (with amendment 1 and its later lines)
commit: tag v0.7.0-rc.1 (final testing on d58db964; after it only the tester's scope review, wiki upkeep and records)
status: accepted
approved_by: adam koc (chat, 2026-11-19 — "ok, release approved"); tagged v0.7.0 on the rc.1 commit
---

# Release candidate v0.7.0-rc.1: several templates per project, and drafts you read before applying

## What changed, in your terms
- **Several templates in one project.** Before: a project could hold one template; `ctxm apply` of a second was
  refused, so stacks had to be joined into one project template in the library. Now: `ctxm apply nix` adds a template
  to a project that already has one. Templates are combined in the order you added them; a layer two templates share
  (such as `coding`) is written once.
- **Update, status, removal.** `ctxm update` brings every template up to date together. `ctxm status` lists the
  templates and, for each file, which templates write it. `ctxm unapply --template nix` takes one template out and
  keeps the others; plain `ctxm unapply` takes everything out in one plan. A template you take out always leaves the
  project: a file of it you edited or deleted stays as you left it and is no longer managed.
- **Drafts.** `ctxm draft add`, `remove`, `add-file`, `remove-file`, `show` and `drop` make a draft of the project's
  setup in `.ctxm/`. `ctxm draft show` lists every file the draft would write and marks each line by where it comes
  from (a template, the project's own, or already in the file); `--porcelain` gives agents the same; `--out <dir>`
  writes the files to a folder for codium. `ctxm apply` with no template name writes the draft after its review.
- **The project's own layer.** Project-specific files and sections (`ctxm draft add-file`) are applied last, on top of
  every template, kept managed through updates, and named "the project's own". Taking every template out leaves them
  in the files as plain text.
- **Web UI.** The project page lists the templates in order and who writes each file. A read-only draft screen shows
  each file with marked lines, its difference to the disk, which files will no longer be managed, and whether the
  library moved since the draft.
- **Version** `ctxm 0.7.0`; the web API contract moves to 0.6.0 (fields and one route added, nothing changed).

## Scope
- **Tasks:** TSK-151–173 (23 tasks; TSK-165, 171, 172, 173 are corrections). Every one passed review, most in one or
  two rounds; no round limit was hit.
- **Defects:** none found in the three milestone tests or the final test.
- **Not in this release:** updating one template alone (comes with template versions, REQ-010, approved for 0.8);
  making or applying drafts from the web UI (the UI only reads them).

## Results
- `scripts/check.sh`: all six steps `ok` (build, lint, test, check-wiki, check-api, check-notices), about 2 min,
  1492 Rust tests plus the web checks.
- Milestone tests: 1 (several templates, CLI), 2 (drafts and the own layer), 3 (API and web UI, including the web UI
  driven in headless Chrome against `ctxm serve`, light and dark, phone width) — all passed, no defects.
- Final testing on d58db964: passed. Scope review removed three milestone tests that worker tests already cover;
  nothing needed speeding up. Release scenarios (`tests/e2e/release/scenarios.sh`, 31 checks) and the journey script
  pass on the nix-built binary. No benchmarks exist in the repository.
- Compatibility: a project applied by 0.6.0 shows byte-identical `ctxm status` under 0.7.0 and moves to the new lock
  format on its next write.
- Size: the static release binary is 8,455,256 bytes (8.1 MiB; 0.6.0 was 7,939,160).

## Acceptance checklist
Build the RC once, then try it in a scratch folder with your own library (nothing outside the folder is changed;
`ctxm apply` and `ctxm unapply` show a plan and ask before writing).

| # | Check | How | Expected |
|---|---|---|---|
| 1 | Build and version | `nix build "git+file:///home/adam/projects/context-manager?ref=refs/tags/v0.7.0-rc.1"` then `./result/bin/ctxm --version` (use this binary as `ctxm` below) | `ctxm 0.7.0` |
| 2 | Two templates | `mkdir /tmp/ctxm-rc && cd /tmp/ctxm-rc && git init -q`; `ctxm apply nix`, answer `y`; `ctxm apply ctxm`, answer `y`; `ctxm status` | the second apply adds to the first (no refusal); status lists `nix, ctxm` |
| 3 | A draft you read first | `printf '## Project\nMy notes.\n' > /tmp/own.md`; `ctxm draft add coding`; `ctxm draft add-file /tmp/own.md --target CLAUDE.md`; `ctxm draft show`; `ctxm draft show CLAUDE.md` | every resulting file is listed; CLAUDE.md's lines are marked by template and its Project section as "the project's own"; nothing outside `.ctxm/` changed |
| 4 | Browse it | `ctxm draft show --out /tmp/ctxm-rc-out`, then `codium /tmp/ctxm-rc-out` | the folder holds the files exactly as the draft would write them |
| 5 | Apply the draft | `ctxm apply --dry-run`, then `ctxm apply --yes <id it printed>`; `ctxm status` | the files equal the folder from 4; CLAUDE.md shows "(…, the project's own)" |
| 6 | Web UI | `ctxm draft remove nix`; `ctxm serve --port 0`, open the printed address, open the project, then *Draft* | the project page lists the templates in order and who writes each file; the draft screen marks lines in words and shows nix's files going |
| 7 | Remove one template after editing its file | `ctxm draft drop`; edit `.claude/rules/nix.md`; `ctxm unapply --template nix`, answer `y`; `ctxm update --dry-run` | the review says the file is kept as it is and no longer managed; nix is gone from `ctxm status`; the update plans nothing of nix |
| 8 | Everything out | `ctxm unapply`, answer `y` | CLAUDE.md keeps your Project section as plain text; `.ctxm/` is gone |
| 9 | Everything builds | in the repository: `scripts/check.sh` | six steps `ok` |

## Important decisions and trade-offs
- **One whole per project** (ADR-022): a project's templates, in the order added, are combined like one template
  linking them, with the project's own layer last; every plan (add, update, remove one, apply a draft) is made from
  that whole onto each file's stored original and merged with the file on disk.
- **Your answers (REQ-009 §6):** updating one template alone waits for template versions (REQ-010, 0.8); a template
  taken out — directly or by a draft — always leaves, an edited file stays as you left it, unmanaged ("a", "It should
  come off a draft list"); section-boundary edits stay reported conflicts, no merge change ("3"); one template is taken
  out with `--template` ("ok"); the own-part default-value limit below is kept for 0.7 ("Keep for 0.7").
- **A draft is the whole setup** (Leader, within REQ-009): applying it sets the project's values to the draft's; a
  draft with no templates is refused.
- **Everything out leaves plain files** (Leader's reading of §2a.8): your own parts stay as plain text and ctxm leaves
  the project; a project with only an own layer never exists.
- **Lock format 6** (records the own layer): 0.7 reads every older lock; a project written by 0.7 is not readable by
  0.6. Plan identifiers printed by 0.6 are not accepted by 0.7 (a fresh `--dry-run` is needed).
- **API:** the old `template` field of a file's status keeps its 0.6 value for compatibility but is not for display;
  the UI reads the new `templates` and `own`.
- **Known limits:**
  - Taking every template out stops safely (nothing written) when a rendered own part uses a template's default value
    the project never set; set the value first. Fixed in 0.8.
  - `ctxm draft show .env` prints a secret file's draft content in your terminal; the server and the plain
    `ctxm draft show` list withhold it. The denylist is the server's rule; the CLI runs as you.
  - `ctxm update` always moves every template; per-template update comes with versions in 0.8.
  - The web UI asks for the draft preview twice (project page and draft screen).
  - `docs/packaging.md`'s "How this was checked" section was last run on 2026-10-13, before the 0.4–0.7 commands; the
    static build itself is unchanged in kind and was rebuilt for this RC.
- **Proposed for 0.8** (for your approval later): two wiki housekeeping tasks from the librarian's release review.
