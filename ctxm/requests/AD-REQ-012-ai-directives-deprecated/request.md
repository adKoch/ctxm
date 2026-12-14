# AD-REQ-012: mark ai-directives as deprecated

Owner, 2026-11-30: "Can you add a note to ai-directives that it's deprecated for usage. We want to use ctxm-templates now."

Lane: **direct**, approved by the owner 2026-11-30 ("Approve, direct lane"). It adds or changes no behaviour, crosses no trust boundary, adds no dependency and leaves no decision to the owner; one worker finishes it in one session.

## Goal
Anyone (a person or an agent) who opens `~/projects/ai-directives` learns at once that it is deprecated for use, and that the templates now live in `~/projects/ctxm-templates`.

## Done when
- `README.md` and `readme.md` of `~/projects/ai-directives` each open with a short deprecation note, before any other content: deprecated for use; use `~/projects/ctxm-templates` (github.com/adKoch/ctxm-templates); this repository is kept for its history.
- Nothing else in the repository changes: no template source, script, test or `CLAUDE.md`/`AGENTS.md` content.
- The library's `scripts/check.sh` passes.
- One commit `AD-REQ-012-direct-deprecated-note: <what changed>` on branch `AD-REQ-012-direct-deprecated-note`, merged into `main` of ai-directives and pushed.

## Out of scope
- Moving the AD-REQ-009 work (collector, library check, test support) from ai-directives into ctxm-templates.
- Archiving the GitHub repository or changing its settings.
- Any change in `~/projects/ctxm-templates`.
