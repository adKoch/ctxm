# Doc map: REQ-010 template versions (release 0.8)

Written by the librarian (map batch, `REQ-010-map`). Pages are under `wiki/pages/`. "Current" is checked against the
code (`crates/`, `web/src/`) at the head of `main`, 2026-11-20. One requirement here: the request set's §2 decisions,
numbered below as R1-R8 after §2 (R1 version tags, R2 release, R3 versioned links, R4 two versions side by side,
R5 status warnings, R6 per-template pins and `update <template>`, R7 web UI selector, R8 existing libraries at 0).

## Pages the request touches (the closest model first)

| Page | What it says | Current | Matters for |
|---|---|---|---|
| `core/library/storage-and-pins.md` | A pin is `(source, commit)`; `open_at` accepts only a 4-40 hex commit id and refuses a branch or tag (`NotACommitId`) | Current (reviewed 2026-10-31; code unchanged) | R1, R6, R8. The tag lookup (`<template>@<n>`) is a new read the adapter does not have; the "a tag is refused" rule stays true for pins and must be restated beside versions |
| `core/library/template-toml.md` | The `template.toml` format; `link` names resolve in the referring template's section; `forked-from = ["name@commit"]` | Current | R3: `link = "coding@3"` changes the link grammar and the "no `@`" assumption in `check_relative` (names). `forked-from` already uses `@<commit>`: the two meanings of `@` must be told apart |
| `core/library/flattening.md` | `flatten`, `flatten_list`: diamond adds nothing, later entry wins, own entry beats linked | Current (2026-11-18) | R4: a diamond of the same template at two versions is not a diamond; both versions are separate layers in link order. A "template reached again" rule needs a version key |
| `core/library/templates.md`, `joining.md` | How templates are composed by link or copy; `compose_link` writes one `link` per source | Current | R3: composing writes versioned links (the latest at the time of release) |
| `core/history/ctxm-folder/lock.md` | Lock `version = 6`; `[[templates]]` (`name`, `source`, `commit`); older versions still read, next save writes 6 and "0.6 cannot read" it | Current | R6, R8: the lock gains a per-template version pin; a new lock version; projects pinned to a commit keep working until their next update |
| `core/history/plans/update-whole.md` | A project's templates move as one whole; `UpdateRequest.template` only picks the project; "updating one template alone is not built" | Current (2026-11-18) | R6: this is the sentence REQ-010 reverses (REQ-009 §2a.4) |
| `core/history/plans/update-plan.md`, `apply-plan.md` | What the plans hold, how they pin | Current | R4, R6 |
| `cli/update-command/README.md` | `ctxm update` flow: `Planner` pins every template to `library.commit()`; "`update <template>` waits on the owner" | Current | R6: the new `update <template>` argument; each template pinned to its own version |
| `cli/update-all/README.md`, `registry-file.md`, `core/history/registry.md` | `update --all <template>` and the registry (per template, project paths) | Current | R6: `--all` moves each project's template to the latest version; read to check nothing else assumes one commit |
| `core/history/status-and-diff/README.md` | `ctxm status` of a project: templates and file states | Current (2026-11-18) | R5: the new notice "a template you use, or one it links, has a newer version" |
| `cli/template-command.md` | `template new`, `template add`: how a command plans and stores one commit | Current (2026-11-10); the closest model for the new `template release` command | R2 |
| `cli/README.md`, `cli/library-and-config.md`, `docs/cli.md` | The command table; `library init` is the only `library` subcommand | Current. No `ctxm library status` exists yet (`LibraryCommand` has `Init` only) | R5: `library status` is a new command. `docs/cli.md` is the user description, not a wiki page |
| `cli/output-and-exit-codes/README.md`, `porcelain.md` | Exit codes, porcelain kinds; existing kinds keep their fields, new needs add kinds | Current | R2, R5: new records for a release review and the status warnings; the exit code for "a release with no change is refused" |
| `cli/apply-command/plans-and-questions.md` | The reviewed plan, identifier, the question defaulting to No | Current | R2: `template release` shows what changed, then asks |
| `server/api-contract.md` (`listTemplates`, `getTemplate`) | The contract and its enums; objects are closed; a contract change is versioned | Current | R7: the version list and the selected version cross the API: minor version bump; the enum/shared-words rule |
| `server/template-editor-api.md`, `server/draft-api.md`, `server/api-writes.md` | Template reads and writes, `getIncoming` | Current | R7, R6: incoming for one template; a write is always against the latest (earlier versions are read-only) |
| `architecture/shared-words.md` | Words defined once in the core and listed in the contract | Current | R5: warning kinds (`unversioned`, `links-older`, `newer-version`) are such words |
| `web-ui/screens/library-views.md`, `web-ui/template-editor/README.md`, `web-ui/lineage/README.md` | The Library's four views; the template's page and editor; what a template inherits from | Current (2026-11-16/17) | R7: the version selector on a template's page; the lineage names versions. Read the screen's file limit page (`screens/structure.md`) before adding a part |
| `web-ui/contract.md`, `web-ui/screens/addresses/README.md` | Client types follow the contract; each screen has its own address | Current | R7: the selected version must be in the address so reload and back work |
| `web-ui/checks/stub-and-tests.md` | The stub answers from the contract's examples | Current | R7: the stub needs a template with several versions |
| `testing/probes/history/history-lock-probes.md`, `update-probes.md`, `testing/library-probes/git-adapter-probes.md` | Probes of the lock, the update and the git adapter | Current | Where the probes for R1, R6, R8 would sit (a 0.7 lock still reads; a moved tag is never followed) |
| `security/README.md`, `security/trust-boundaries.md` | Trust boundaries | Current | R1: a tag name is outside input in a path-like name; see New spaces |
| `glossary/library-terms.md`, `project-terms.md`, `behaviours.md` | Terms; the behaviour glossary is empty | Current; `pin`, `template` and `lock` are defined with "one commit" | All: the terms below change |

## Missing (knowledge about today that no page holds)
- No page says what `LibraryCommand`/`TemplateCommand` hold in total (the cli README lists `library init` and `config`
  without a page). Not written: it is small, and the new commands will have their own pages.
- Nothing missing that blocks the plan. All the pages above are current against the code.

## New spaces (pages the work will create)
| Page | Where | What it should cover |
|---|---|---|
| `template-versions.md` | `core/library/` | What a version is (`<template>@<n>` tag on the release commit), unversioned = files differ from the latest tag, version 0 for an untagged template, a released version never changes, how a link names a version and how an unversioned link is written at release. The read the git adapter adds (tag lookup) |
| `template-release.md` | `cli/` | `ctxm template release <name>`: the review of changes since the last version, the question, the refusal when nothing changed, exit codes, porcelain records |
| `library-status.md` | `cli/` | `ctxm library status` and the project `ctxm status` warnings (R5): the three warning kinds, wording in `coding@3` form, exit code, porcelain kinds |
| `two-versions.md` | `core/library/` (or a section of `flattening.md` if it stays under 600 words: it is 469 now, so a new page) | R4: layers by link order, the later wins, how a diamond is told from two versions, what status says |
| `version-pins.md` | `core/history/` | The lock's per-template version pin, the lock version, reading a 0.7 lock, `update` and `update <template>`, how this closes REQ-009 §2a.4. Likely replaces the "one commit" paragraphs in `lock.md` and `update-whole.md` (keep each under 600 words and the folder at most 10 items: `core/history/` and `core/library/` must be checked for the folder limit when these are added) |
| `template-versions.md` | `web-ui/screens/` | The selector on a template's page, the latest by default, earlier versions read-only, the address of a version |
Each new page goes in its folder's `README.md` and the index. Folder counts to check at writing time: `core/library/`
(has `writes/` and many pages), `cli/` (7 items now, two more make 9), `web-ui/screens/` (9 items).

## Behaviours
Touched (existing glossary terms): none; the behaviour glossary is empty (`glossary/behaviours.md`). Terms that change
meaning and must be edited in the glossary when the set is built: `pin` (library-terms: now a template version, with a
commit as the old form), `lock`, `list of templates` (project-terms), `template` (versioned).

New (proposed names; the domains are the code folders):
| Proposed name | Meaning | Domains |
|---|---|---|
| `release-template` | The owner tags a template's next version after reviewing what changed since the last one | cli, core, library-git |
| `check-library-versions` | The owner reads which templates have unversioned changes or link an older version (`ctxm library status`) | cli, core, library-git |
| `use-two-versions` | A project applies templates that link different versions of one template and both are read, the later winning | core |
| `update-one-template` | The owner moves one template of a project to its latest version (`ctxm update <template>`) | cli, core, library-git |
| `check-project-versions` | `ctxm status` in a project says a template it uses, or one they link, has a newer version | cli, core |
| `choose-template-version` | In the web UI the owner picks a version of a template; the latest shows first and earlier ones are read-only | web, server, core |
`update-one-template` could also be read as part of the existing update flow, but no behaviour for update exists in the
glossary, so none is reused. Merge `check-library-versions` and `check-project-versions` if the owner reads both as
"see the warnings" (the request set's R5 names both): kept apart because they are two commands.
Same as: none.

## Gaps and questions for the owner
1. Gap, not in the request set: a template name or a version tag is outside input in a git ref (`<template>@<n>`).
   Template names may be nested (`group/inner`) and `check_relative` refuses names with no `@` rule; what a template name
   may hold once `@` means a version is not stated. The wiki cannot say it until the set does.
2. Question: R6 pins projects per template, but `update --all <template>` and the registry are per template name today;
   does `--all` move to the latest version, or to a version the owner names? The set says only "latest".
3. Question: R4 a "later one wins" across two versions of the same template: if both versions write the same fragment
   and target, is that one entry (the same pair) or two? `flattening.md` treats equal fragment and target as one.
4. Question: R2 the exit code for a release refused because nothing changed; the cli table (0, 1, 2, 3) has 2 for "a
   state the user must act on", which does not clearly fit.
5. Question: R8 "projects pinned to a commit keep working": must a version-0 lock be written back as version pins on
   the next update, or may the lock hold both forms?

## Amendment 1 (map re-run, `REQ-010-map`, 2026-11-20)
Changes to the map above, for the amendment only. Where it conflicts with a row or line above, this section wins.
New R-numbers: R9 version form and name grammar (A1.1), R10 order (A1.2), R11 named version in `apply`/`update`
(A1.3), R12 pin to a commit (A1.4), R13 release with no change (A1.5), R14 clash warning (decided d).

### Pages: changed reading
| Page | Change from the amendment |
|---|---|
| `core/library/storage-and-pins.md` | R9: tags are `<template>@<version>` with `x.y[.z][-suffix]`, not `<n>`. R12: a pin is now a version or a commit; the commit form is the existing `open_at` rule; the "branch or tag is refused" rule stays for a commit pin. Needs the tag-lookup read to list tags by prefix and release time (R10 needs the tag's creation time) |
| `core/library/template-toml.md` | R9: `link = "coding@2.1-a"` and an unversioned link; `forked-from = ["name@commit"]` shares `@`. Last-`@` rule means `team@2.0@1.1` is name `team@2.0`, version `1.1`. `check_relative` must allow `@` in names (it refused it: answers the old gap 1) |
| `core/library/flattening.md`, `two-versions.md` (new) | R14: two layers, later wins, no change to "equal fragment and target is one entry" for flatten itself; the warning is a separate result, not a flatten effect |
| `core/history/ctxm-folder/lock.md`, `version-pins.md` (new) | R12: `[[templates]]` holds a version or a commit per template (both forms in one lock); a 0.7 commit lock moves to versions at the next update |
| `cli/update-command/README.md`, `cli/apply-command/*` | R11: the argument `name@version`, parsed by the last `@`; `update coding@2.0` may move to an older version (the plan marks it a downgrade, a risk mark per CLI rule 7); R12 command form for a commit pin is proposed by the planner (decided e) |
| `cli/output-and-exit-codes/*` | R13: exit code 2 for a release with no change (table row exists: "a state the user must act on"); R14 adds a porcelain kind for the clash warning |
| `core/history/status-and-diff/README.md` | R12: a commit pin is shown as a commit; R14: the clash warning with entry, both versions and the newer release that removes it |
| `web-ui/screens/library-views.md`, `server/api-contract.md` | R10: the version list is in the ordered form, latest first; a version string with `.` and `-` crosses the API (a pattern, not an enum, in the contract; the contract must also carry a pin that is a commit) |
| `security/trust-boundaries.md` | R9: a version suffix is outside input into a git tag name: the allowed characters (letters, digits, `-`, `.`) are a boundary check; the contract's refusal for others needs an abuse-case test. Add `..`-like suffixes (`.`, `..`) to the abuse cases |
| `glossary/library-terms.md` | `version` (new term: `x.y[.z][-suffix]`), `latest` (first in the order), `pin` (version or commit), see Behaviours |

### Missing
- Nothing new. The version order and the last-`@` rule are not in any page; they go into `template-versions.md`.

### New spaces: changes
| Page | Change |
|---|---|
| `core/library/template-versions.md` | Now: version grammar and the suffix charset, the owner names it at release, the tag `<template>@<version>`, the order (numbers as numbers with a missing third number as 0, then release time newest first; no suffix is ordered like the rest), "latest", the last-`@` rule and the `team@2.0@1.1` example. Drops "version 0 for an untagged template" and "tags the next number". An untagged template has no version: the doc must say what status shows for it (see question 6) |
| `cli/template-release.md` | Now: `ctxm template release <name> <version>`, refusal of an existing version, refusal with exit code 2 when nothing changed, a malformed version refused |
| `core/library/two-versions.md` | Now also: the warning (entry, both versions, newer release of the linker that removes the clash) and where it shows (the plan and `ctxm status`) |
| `core/history/version-pins.md` | Now also: the commit pin and the pin form in the lock; the command to pin to a commit is not named yet |
| `cli/library-status.md` | Unchanged except the order: versions listed latest first |
| `web-ui/screens/template-versions.md` | The selector lists versions in the order, latest first; a commit pin of a project is not a library version (not a selector entry) |
Folder counts unchanged.

### Behaviours
New: `pin-template-to-commit` (the owner pins one template of a project to a library commit; status names it as a
commit; domains: cli, core, library-git). Changed: `release-template` (the owner names the version and the release is
refused if nothing changed or the version exists; same name, wider meaning); `update-one-template` (also to a named
or older version: `update coding@2.0`; same name); new use for `use-two-versions` (adds the warning; no new name).
`apply` with a named version is part of the existing apply flow; no behaviour reused or added.
Retired: none. Same as: none.

### Earlier questions
1. Answered (names may contain `@`; last `@` separates; `team@2.0@1.1`). The wiki still needs the allowed set for
   other characters of a name and the version suffix charset is given (decided b), so the boundary gap closes except
   for the name's other characters, which are unchanged.
2. Partly answered: `update coding@2.0` names a version for one project; `update --all <template>` is still not
   said (latest, or a named version?). Still open.
3. Answered (decided d: two layers, later wins, a warning). Open detail: "same entry" means the same fragment and
   target, as `flattening.md` says; confirm.
4. Answered (A1.5: exit code 2).
5. Answered (A1.4: commit pins and version pins both exist; a 0.7 lock moves to versions at the next update).

### New questions
6. What do `status` and `library status` show for a template with no release yet (version 0 was dropped)? Is it
   applied at the library's current commit?
7. A link with no version is written at release as the latest then: does the "latest" take the release time into account
   at the moment (a version released later with the same `x.y` becomes the latest and the old link stays on the old one)?
8. Warning (d): a clash between a version and a commit pin: is it reported? Which layer is "later"?
9. Downgrade (`update coding@2.0` to an older version): is a confirmation or a risk mark wanted beyond the plan's
   normal question?

Gaps: the name's other characters (beyond `@`) in the `check_relative` rule are not stated; the pin-to-commit command form is for the planner (decided e).
Questions: 2, 3 (confirm), 6, 7, 8, 9 above.
Proposed: none.
