# 2026-11-29: RC v0.8.0-rc.1, documentation examples

## The owner's words
> It would be good if some new features and descriptions had example cli invocations with example output as it is usual
> with good documentation

## Main's reading (on the owner's delegation for 0.8)
- This is a change asked at RC acceptance: per CLAUDE.md ("The owner asks for changes: fix items, then the next RC") it
  becomes one fix item, `v0.8-doc-examples`, then `v0.8.0-rc.2`. The other RC questions stay open.
- Where: `docs/cli.md`, the user's reference (618 lines, 2 code blocks today). The wiki is the agents' and is not asked.
- Which: the commands and descriptions 0.8 added or changed: `template release`, `show <template>` and `show
  <template>@<version>`, `library status`, `apply <t>@<v>` and `--commit`, `update <t>` and `update <t>@<v>` (with the
  downgrade mark), the two-versions clash warning in a plan and in `status`, `status`'s version warnings, `draft
  set-var`/`remove-var` and `apply --var` with a draft, `config library`, and a refusal or two (a moved release, a
  never-released template).
- Output must be the real output of 0.8.0, not written by hand: captured from the built binary in a throwaway home and
  library by a script, so the examples cannot drift; a check compares them on change.

## The owner, later the same day
> it's ok if output is a bit made up for readability and point sake

- Main: examples may be shortened and tidied (made-up names, ids, paths, `...` for left-out lines) but keep the real
  shape and words of 0.8.0's output, taken from one run in a sandbox, so a reader is never misled. No comparing test
  or regenerating step is required.

## The owner, on the RC record itself
> this document is way too straining to read. It should be done as good documentation documents are with mostly visual
> examples like I previously mentioned along with short lists and paragraphs or other known ways of making it easy and
> not tiring to comprehend

- Main: the record is rewritten in that form: a one-screen summary, each change shown as a terminal example with its
  output, short lists and tables, the decisions as a short list with main's recommendation each; the long detail
  (every decision, every number, every proposal) stays in the rc.1 record, which the new one links to, so nothing is lost.

## The owner, on rc.2
> Approve, tag v0.8.0

- Main: v0.8.0-rc.2 is accepted as it is; `v0.8.0` is tagged on the rc.2 commit (25dd8653). The owner gave no answer to
  the record's Decide list: what 0.8.0 ships for questions 1-12 stands; the ones marked "fix after" or "Your call"
  (5, 7, 8, 9, 12) and the owner's own steps (collector review, ADR-023, the advisories update, the install) stay open
  after the release.

## The owner, after the release
> yes, let's do them and in the meantime let's install the new version

- Main: the 97 class A cleanups of `ctxm/main/proposals-sort-0.8.md` go to `planner` (task `v0.8-cleanups-plan`); the
  owner asked for the install, so main runs `scripts/install.sh` (default folder `~/.local/bin`).

## The owner, on where the library lives
> let's make a ~/projects/ctxm-templates and host it there. Let's also make it a private repo in github and push there

- Main: the real library was ctxm's default folder `~/.local/share/ctxm/library` (head 907e900, 53 commits, no
  remote); the config had been pointed at a probe's folder (`ctxm/tmp/AD-REQ-009-A8-collector-0-8-lock/probe2/lib`).
  Cloned to `~/projects/ctxm-templates`, scanned for secrets (none), created `github.com/adKoch/ctxm-templates`
  (private) and pushed `main`; `ctxm config library /home/adam/projects/ctxm-templates`. `ctxm status` exits 0, every
  managed file unchanged. The old default folder is kept as it is.

## The owner, on the cleanups' release
> A 0.8.1 patch

- Main: the plan `ctxm/plans/v0.8.1.md` (was `v0.8-cleanups.md`, planner run `v0.8-cleanups-plan`) is release 0.8.1,
  its two milestones as written; the library group AD-F1..F3 runs beside it, in no ctxm release.

## The owner, on the guard's `..` gap (2026-11-30)
Main asked: "Should the guard hook resolve `..` in paths before checking?" (proposal `guard-dot-dot-paths`: the ctxm
guard lets `sub/../<managed file>` and `a/../.ctxm/x` through, in 0.8.0 too).
> Not now

- Main: the guard stays as it is in 0.8.1; `guard-dot-dot-paths` and `guard-refusals-saved-test` stay open for a later
  request set.

## 2026-11-30: the commits in ctxm-templates
Owner: "the new stuff in ctxm-templates is mine. Is it disrupting anything?"

## 2026-11-30: ai-directives deprecated
Owner: "ok, can you describe to me what actually this small release is about." (answered: the 0.8.1 cleanups)
Owner: "Are you changing any templates?" (answered: only AD-F1–F3 in ai-directives, unpublished)
Owner: "Can you add a note to ai-directives that it's deprecated for usage. We want to use ctxm-templates now."
Main drafted `ctxm/requests/AD-REQ-012-ai-directives-deprecated/request.md`, direct lane, for the owner's approval.
Owner: "Approve, direct lane" (AD-REQ-012, as drafted).

## 2026-11-30: v0.8.1-rc.1, F1
Owner: "Keep the new look" (F1, the warning bars' shared yellow style from 7G).
