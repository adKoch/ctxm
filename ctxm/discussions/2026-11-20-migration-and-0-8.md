# 2026-11-20: ctxm moves onto its templates; preparing 0.8

## Migration
- Template work for the migration: "let's do all template work for now" (ai-directives REQ-008).
- Draft of ctxm's setup: "Yes, draft it". Switch-over: "Yes, switch over". Old reviewer notes: "yes, delete them,
  then commit, push and switch over". First librarian seed batch: "Yes, seed"; committed on "Yes, commit and push".

## Readiness for the next release
The owner asked: "Is everything ready wit hthe migration to try to do next release in new setup? You can also
propose what else from leftovers here should go into that release".

main's answer (summary): ready except (1) REQ-010 is still in the archive format, (2) 12 open proposals are still in
the archive, (3) the network-security audit rule and the nix time-budget rule are not met; also open: the
`wiki/guidelines.md` update. Proposed 0.8 scope: REQ-010; draft variable values from the CLI and the own-part
default-value fix (0.7's known limit); a dependency audit and a time budget for `check.sh`; Chromium from the flake
for the browser check (main's lean: include); the porcelain-kept-unmanaged correction; wiki housekeeping by the
librarian. Left out: rendering resource limits (before subscriptions), reserved paths (later), TOML spacing ("Later
release", 2026-11-10), test tags and failure history (out of scope for now).

## Decision
The owner: "ok do any prerequisites as you recommend. I want to start a new release in another fresh session to test
new setup."

Taken as the owner's yes to main's recommendations of 2026-11-20:
- 0.8 scope as proposed above, including Chromium from the flake.
- `wiki/guidelines.md` brought to the new setup (`records/` and `agents/` the archive; doc maps instead of the
  finished-task section; front matter and sourced rule lines kept).
- Test tags and failure history out of scope for now (the coding template's no-tagging-command rule applies).
- The folder-README tree stays the wiki's index; full folders are split when a page needs room; archive references
  to old `agents/` scripts stay.
The new request sets REQ-011 and REQ-012 are drafted for the owner's approval in the new session; REQ-010 was
approved on 2026-11-18.

## Starting 0.8 (new session)
- The owner asked: "I thought this release is mainly about versioning. What else is there?" main listed REQ-011,
  REQ-012, the porcelain-kept-unmanaged correction and the wiki housekeeping.
- The owner: "All those approved. Let's begin". REQ-011 and REQ-012 approved; 0.8 scope is REQ-010, REQ-011, REQ-012,
  the correction and the librarian's wiki batches.
