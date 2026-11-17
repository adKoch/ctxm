---
id: REQ-006
title: Web UI shows what a template inherits from, coloured by kind
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-16 — "Approve")
release: 0.6
---

# REQ-006: What a template inherits from, in the web UI

Source: the owner on 2026-11-16 (screenshot of the Library screen): "in our ui, it would be useful to have an
aditional section with list on who given template inherits from, ideally in different colour based on type"

## 1. Problem
A Library card shows only the description. Which templates a template builds on is written in the description by
hand ("Links agents-metawork (and through it agents-base)"), so it can be wrong or missing. The template page lists
direct links among its entries and the forked-from sources, but it does not show templates reached through a link.

## 2. Decisions [DECIDED, owner, 2026-11-16, choices as offered]
1. **Kinds told apart by colour:** "Direct / indirect / fork (Recommended)": "Direct link in one colour, linked
   through another template in a second, forked-from (copied) in a third. Uses data that already exists." Not
   chosen: direct / indirect only; a new template category field in `template.toml`.
2. **Where:** "Library cards and template page (Recommended)": "A short coloured list on each Library card, and the
   full list on the template's own page." Not chosen: cards only, template page only.

## 2a. Leader's proposals [APPROVED, owner, 2026-11-16]
1. Kind is never shown by colour alone: each entry also carries a text or icon label, and the colours meet the
   UI's contrast rules in light and dark themes (accessibility).
2. An indirect entry names the template it comes through (e.g. "agents-base via agents-metawork").
3. A template reached both directly and indirectly is listed once, as direct.
4. Each listed name opens that template's page. A forked-from source that no longer exists in the library is shown
   but not a link.
5. The Library filter keeps matching names only (no filtering by lineage in this requirement).

## 3. Constraints [APPROVED, owner, 2026-11-16]
- No change to the `template.toml` format.
- A template with nothing to list shows no empty section.

## 4. Acceptance [APPROVED, owner, 2026-11-16]
```gherkin
Scenario: Library card lists direct and indirect links in different colours
  Given game-code links agents-metawork, and agents-metawork links agents-base
  When the owner opens the Library
  Then the game-code card lists agents-metawork as direct and agents-base as indirect via agents-metawork
  And the two kinds have different colours and different labels

Scenario: Forked-from sources are listed as a third kind
  Given a template made by joining two templates by copy
  When the owner opens the Library and that template's page
  Then both sources are listed as forked, in a third colour with its own label

Scenario: Template page shows the full list
  Given a template with direct, indirect and forked-from entries
  When the owner opens its page
  Then an "Inherits from" section lists all of them, each name opening that template's page

Scenario: Nothing to list
  Given a template with no links and no forked-from sources
  When the owner opens the Library
  Then its card shows no inherits-from section
```

## 5. Amendment 1 [DECIDED, owner, 2026-11-16, after trying v0.6.0-rc.1]
Source: the owner, with a screenshot of the rc.1 Library: "Can we actually make it so that we have inherits directly
from and inherits indirectly from sections with indirect being hidden by default but can be clicked to be shown.
direct is also clickable but is open by default"

Choices as offered:
1. **Where:** "Cards and template page (Recommended)": "The same two collapsible sections on Library cards and on
   the template's page." Not chosen: cards only.
2. **Forked sources:** "In the direct section (Recommended)": "Listed in 'Inherits directly from' with their
   'forked' badge, since the template was made straight from them." Not chosen: an own third section, open or
   closed.
3. **Remembering:** "No, reset on reload (Recommended)": "Each section opens or closes per card; after a reload,
   direct is open and indirect closed again." Not chosen: remember per browser; one toggle for all cards.

Replaces REQ-006 §2.2's single list. §2a (labels, "via", listed once as direct, names open templates, filter) and
§3 still hold.

## 6. Amendment 2 [DECIDED, owner, 2026-11-17, after reading v0.6.0-rc.2]
Source: the owner: "ok, but with these section there is no point to add an additional pill with direct/indirect"

- Inside the two sections, direct and indirect entries carry no kind badge: the section title says the kind.
- Forked sources keep their **forked** badge, because they share the direct section with direct links (Leader's
  reading: only "direct/indirect" pills were named).
- §2a.1 now reads: the kind is never shown by colour alone; the section title, or the forked badge, says it in words.
