---
id: REQ-007
title: Sort templates by how much they inherit; a graph of the library
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-17 — "Approve")
release: 0.6
---

# REQ-007: Sort by inheritance, and a library graph

Source: the owner on 2026-11-17, while trying v0.6.0-rc.3: "can we make it so that in our views we sort our
templates by amount of inheritence? So if it inherits just from 1 it's 1 if its base its 0, but if its directly
from 1 and indirectly from 3 its 4? Could we also make a graph view where we should relations somehow? And add also
a sort option by the filter textbox"

## 1. Problem
The Library lists templates by name only. With REQ-006 each template shows what it inherits from, but there is no
way to see the bases first, or to see the whole library's links at once.

## 2. Decisions [DECIDED, owner, 2026-11-17, choices as offered]
1. **Release:** "Add to 0.6 as rc.4": "Hold 0.6 until sorting and the graph are built and tested." Not chosen:
   accept rc.3 and plan this as 0.7.
2. **Count:** "Count forked too (Recommended)": "Count = everything in both sections: direct links + forked sources
   + indirect links." Not chosen: links only.
3. **Sort options:** "Name, inheritance ↑↓; default name (Recommended)": "Options: name A–Z, fewest inherited
   first, most inherited first. Default stays name A–Z as today; ties sort by name." Not chosen: default fewest
   first.
4. **Graph:** "Library tab, whole library (Recommended)": "A 'Graph' toggle on the Library screen showing all
   templates as nodes with arrows for links (solid) and forks (dashed), bases at the top; clicking a node opens the
   template." Not chosen: per template on its page; both.

## 2a. Leader's proposals [APPROVED, owner, 2026-11-17]
1. **Where the sort applies:** the Library list, and the template list in Compose (it has the same filter box).
   The Projects screens list projects, not templates, so they are out.
2. **The count** is the number of entries REQ-006 lists for the template (each template once), so it matches what
   the card shows. A base is 0. A template whose `template.toml` cannot be read sorts as 0, after the others with 0.
3. **The sort choice is not remembered** across reloads, like the sections (REQ-006 amendment 1); the filter and the
   sort work together.
4. **The graph** draws each template once. Links point from a template to what it links; forks are drawn
   differently from links and never by colour alone (a dashed line and a legend). Bases are in the top row, and each
   template sits below everything it inherits from. The filter box dims templates that don't match. A template with
   a link problem (loop, missing template) is marked, and a missing linked or forked template is shown as a plain
   node marked "not in the library".
5. **No new library dependency** for the graph unless the worker shows the drawing cannot be kept simple without
   one; that would come back to the owner first.
6. **The graph is usable** by keyboard (Tab through nodes, Enter opens) and readable in both themes and at phone
   width (it may scroll inside its own area; the page does not scroll sideways).

## 3. Constraints [APPROVED, owner, 2026-11-17]
- No change to `template.toml` or the API: the count and the graph come from the lineage the API already returns.
- REQ-006 (with its amendments) still holds for cards and pages.

## 4. Acceptance [APPROVED, owner, 2026-11-17]
```gherkin
Scenario: sort by how much a template inherits
  Given agents-base inherits from nothing, agents-metawork links agents-base,
    and coding links agents-metawork (so it inherits from 2)
  When the owner picks "fewest inherited first" next to the filter
  Then agents-base (0) comes before agents-metawork (1), which comes before coding (2)
  And "most inherited first" gives the reverse, ties sorted by name

Scenario: forked sources count
  Given a template forked from two templates that links one more, which links one other
  Then its count is 4

Scenario: sort and filter together, default unchanged
  When the owner opens the Library
  Then the templates are sorted by name, as today
  And a filter keeps the chosen sort

Scenario: the graph
  Given the library above
  When the owner switches the Library to Graph
  Then every template is drawn once, with an arrow for each link and a different, labelled line for each fork
  And bases are at the top, and clicking or pressing Enter on a node opens that template

Scenario: graph problems and filter
  Given a template linking a missing template, and the filter set to "agents"
  Then the missing template is shown as "not in the library", and templates not matching "agents" are dimmed
```

## 5. Leader's correction, 2026-11-17 (after approval)
§2a.1 said the template list in Compose "has the same filter box". It does not: Compose lists templates with an Add
button and no filter. It stays in scope as approved, with its own sort control and the same options and default.

## 6. Amendment 1 [DECIDED, owner, 2026-11-17, after reading v0.6.0-rc.4]
Source: the owner: "Lets make fewest inherited default sorting. Does it make sense to make inheritance arrows
different colours based on type of inheritance in the graph view?"

1. **Default sort:** *Fewest inherited first* replaces *Name A–Z* as the default, in the Library and in Compose
   (replaces §2.3's default; a reload goes back to *Fewest inherited first*).
2. **Graph colour:** "Yes, forks in accent (Recommended)": "Forks get the forked pill's accent colour, links stay
   neutral; contrast checked in both themes. Goes into rc.5 together with the new default sort." Not chosen: line
   style only. Dashes, arrowheads and the legend stay, so colour is never the only sign (§2a.4). The Leader's answer
   before the choice: the graph draws only links and forks; indirect inheritance is a chain of links, so it gets no
   colour of its own.
