---
release: v0.6.0-rc.1
plan: records/transition/release-management/v0.6-plan.md
requirement: REQ-006
commit: tag v0.6.0-rc.1 on 587d3f5 (final testing on 587d3f5)
status: changes requested (owner, 2026-11-16 — REQ-006 amendment 1, TSK-135)
approved_by:
---

# Release candidate v0.6.0-rc.1: what a template inherits from

Your request on 2026-11-16, made from a screenshot of the Library: show which templates a given template inherits
from, in different colours by type.

- **Library cards** list what the template inherits from, under the description. Each entry has a coloured badge
  with a word for its kind: **direct** (linked by the template), **indirect** ("via" the template that links it) and
  **forked** (copied from it, with the commit) (TSK-132).
- **The template page** has an "Inherits from" section with the full list. Each name opens that template's page. A
  forked source no longer in the library is shown as plain text, marked "(not in the library)". A link loop or a
  missing linked template is shown there as a problem (TSK-132).
- **Forked sources are listed once.** The old "Copied from" card is gone; your choice "Drop it" (TSK-133).
- **The local API** gives the same list in its library and template answers, so the UI no longer depends on what a
  description says (TSK-131). The API contract moves from 0.4.0 to 0.5.0, only adding a field.

## Scope
- **Tasks:** TSK-131 (API), TSK-132 (UI), TSK-133 (your "Drop it"), TSK-134 (version 0.6.0).
- **Milestones:** 1 (TSK-131, 132), 2 (TSK-133), each tested and passed; final testing on 587d3f5 passed.
- **Review:** all PASS in round 1, apart from TSK-131 in round 2. Round 1 found that some link loops went unreported
  (two templates both already listed that link each other); fixed and tested against the existing link check.

## Results
- `scripts/check.sh`: all six steps `ok`, about 2 minutes.
- Final testing: every scenario passed, through the API, headless Chrome (light and dark themes, phone width, no
  contrast failures) and the built binary. No tests were removed or merged in the scope review.
- Release scenarios: 31 ok, 0 FAIL.
- Binary: 7,939,160 bytes (0.5.1: 7,943,256). Archive `ctxm-0.6.0-source.tar.gz`. API contract 0.5.0.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Everything builds and passes | `scripts/check.sh` | six steps `ok` |
| 2 | Install the new version | `scripts/install.sh`, then `ctxm --version` from another folder | `ctxm 0.6.0` |
| 3 | Direct and indirect on a card | `ctxm serve`, open the Library | the game-code card shows **direct** agents-metawork and **indirect** agents-base via agents-metawork, in two colours |
| 4 | Forked on a card and page | Compose a template by copying two templates, open the Library and its page | both sources listed as **forked** with the commit, in a third colour; on the page they appear once, and there is no "Copied from" card |
| 5 | Names open templates | On game-code's page, click agents-base under "Inherits from" | agents-base's page opens |
| 6 | Nothing to list | Open a template with no links and no copies (e.g. coding) | no "Inherits from" section on its card or page |
| 7 | Themes and phone width | Switch to the light theme, then narrow the window | badges readable, the word says the kind, the description stays visible |

## Important decisions and trade-offs
- **Colours reuse the existing badge tones** (direct: info, indirect: neutral, forked: accent), which are already
  checked for contrast in both themes. The kind is always written as a word too, so colour is never the only sign.
  Trade-off: **forked** has the same colour as the older **copy** (made-by-copy) badge on cards; they differ by
  word. A distinct colour would be a new task.
- **"via" names the template that links the ancestor directly.** In a → b → c → d, d is shown "via c". (Leader,
  within REQ-006 §2a.2; the reviewer agreed.)
- **A template reached both directly and indirectly is listed once, as direct** (REQ-006 §2a.3).
- **Names on Library cards are not links**; the card's own name stays its only link. On the template page they are.
- **Problems never break the list.** A link loop or a missing linked template is reported with the same words as
  the existing link check, and the Library still loads. A template whose `template.toml` cannot be read shows its
  problem as before and no inherits-from list.
- **The template page no longer shows the raw `forked-from` entries**; the API still returns `forkedFrom`.
- **No change to `template.toml`**; the list is worked out from links and `forked-from` already stored.
