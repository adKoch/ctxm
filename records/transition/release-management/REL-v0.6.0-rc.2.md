---
release: v0.6.0-rc.2
plan: records/transition/release-management/v0.6-plan.md
requirement: REQ-006 (with amendment 1)
commit: tag v0.6.0-rc.2 on 5a8e63a (final testing on f34efe4; after it only the tester's driver update and wiki upkeep)
status: changes requested (owner, 2026-11-17 — REQ-006 amendment 2, TSK-136)
approved_by:
supersedes: REL-v0.6.0-rc.1.md (changes requested by the owner, 2026-11-16)
---

# Release candidate v0.6.0-rc.2: inherits directly and indirectly from

Everything in rc.1 (REL-v0.6.0-rc.1.md), plus the change you asked for after trying it (REQ-006 amendment 1,
TSK-135):

- **Two sections** replace the single "Inherits from" list, on Library cards and on a template's page:
  - **Inherits directly from**, open by default: the templates it links, and the ones it was forked (copied) from,
    still marked **forked**.
  - **Inherits indirectly from**, closed by default: templates reached through another link, each "via" the one that
    links it.
- **Each section title is a button**: click it, or press Enter or Space on it, to open or close the section. Each
  card toggles on its own; after a reload, direct is open and indirect closed again.
- **No empty sections**: a template with only direct links shows no indirect section; a template that inherits from
  nothing shows neither.

## Scope
- **Tasks:** TSK-131, 132, 133, 134 (rc.1) and TSK-135 (your change). TSK-135 passed review in round 1.
- **Changed since rc.1:** web UI only; the API, CLI and version are as tested in rc.1.

## Results
- `scripts/check.sh`: all six steps `ok`.
- Final testing at f34efe4:
  - every TSK-135 scenario passed, including keyboard use and the reset after reload;
  - the rc.1 UI scenarios passed again with the sections open;
  - light and dark contrast passed with every section open, the focus ring shows in both themes, there is no
    sideways scroll at 390 px, and there are no CSP violations.
- `ctxm --version` and `nix run .# -- --version` print `ctxm 0.6.0`; the archive is `ctxm-0.6.0-source.tar.gz`; the
  release scenarios script has no failures.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Everything builds and passes | `scripts/check.sh` | six steps `ok` |
| 2 | Run this RC | `nix run "git+file:///home/adam/projects/context-manager?ref=refs/tags/v0.6.0-rc.2" -- serve --port 0`, open the printed address | `ctxm 0.6.0` UI loads |
| 3 | Default state on a card | Library, the coding card | "Inherits directly from" open with agents-metawork; "Inherits indirectly from" closed |
| 4 | Open and close | Click "Inherits indirectly from", then again; do the same for direct, also with Tab and Enter | the indirect list (with "via") shows and hides; direct hides and shows |
| 5 | Each card on its own, reset on reload | Open indirect on two cards, close direct on one, reload | after the reload all are back to direct open, indirect closed |
| 6 | Template page | Open coding's page; open the indirect section; click a name | same two sections; names open that template's page |
| 7 | Forked in direct | Compose a template copying two templates, open its card and page | both sources under "Inherits directly from", marked **forked**, once each |
| 8 | Nothing to list | A template with no links and no copies | no section on its card or page |
| 9 | Themes and phone width | Switch theme, narrow the window, open every section | readable, no sideways scroll |

## Important decisions and trade-offs
- All the rc.1 decisions still hold (REL-v0.6.0-rc.1.md): the colour reuse, so **forked** shares its colour with the
  older **copy** badge; "via" names the template that links it directly; listed once, as direct, when reached both
  ways; problems never break the list; no change to `template.toml`.
- **Your three choices (amendment 1):** sections on both cards and the page; forked sources in the direct section;
  nothing remembered across reloads.
- **Order on the template page** is now direct links, then forked sources, then (in its own section) indirect ones.
  In rc.1 it followed the API's order across kinds.
- **The template page has no "Inherits from" heading any more**; the two section titles are the headings. In the
  rare case of a link problem with nothing to list (e.g. a template that links itself), the problem line shows in
  an untitled card. (Reviewer suggestion, left as is.)
- **Section titles on Library cards are buttons**, next to the card's name link. Names inside a card's list are
  still plain text; on the template page they are links.
