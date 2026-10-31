---
id: REQ-003
title: Web UI — Markdown preview, draggable sources, template descriptions
status: draft
owner: adam koc
approved_by:
release: 0.3
---

# REQ-003 — Web UI: Markdown preview, draggable sources, template descriptions

Source: the owner on 2026-10-31, while 0.2 was being finished: "ok, let's start just planning next release without
starting anything yet."

## 1. Requests (owner's words, 2026-10-31)
1. **Markdown preview:** "can we have a switch between original and preview for .md files?"
2. **Draggable sources:** "Sources and order to apply them should be draggable with proper dragging icons being also
   on the left to the text." Today Compose orders its sources with "move up" / "move down" buttons.
3. **Template description:** "When inside library with chosen template we need to have also description that can also
   be edited. It should be treated as md which is in preview unless edit is pressed, then it shows up unrendered."
   Today a template's `description` is an optional string in its `template.toml` (`[template]`). The library list
   shows it, and the UI cannot change it.

## 2. Decisions [DECIDED, owner, 2026-10-31, choices as offered]
1. **Where the switch is:** "Every read-only view (Recommended)": "Fragment viewer, a project's files and the template
   preview: anywhere a whole .md file is shown read-only. Diffs and the merge view stay as text."
2. **Renderer:** "Vetted library (Recommended)": "An established renderer (e.g. markdown-it) with raw HTML off, links
   limited to safe schemes and outside images shown as their alt text. Adds the first runtime dependency to the page
   (ADR-012 review). Full CommonMark: tables, code blocks, nested lists." This amends REQ-002 §3 ("No new runtime
   dependency in the page") for this one renderer; an ADR records the choice.
3. **Description editing:** "Save = one library commit" ("Each save writes the template.toml description and makes
   one commit in the library, like compose does. Subscribed (read-only) templates can't be edited."); "Also when
   composing" ("Compose gets an optional description field"); "Multi-line Markdown" ("stored as a TOML multi-line
   string; the library list shows only its first line").
4. **Dragging:** "Handle + keyboard (Recommended)": "A drag handle (⋮⋮) on the left of each source. The handle is also
   focusable: Space picks it up, arrow keys move it, Space drops. The up/down buttons go."

## 3. Constraints [PROPOSED]
- REQ-002 §3 stays, except for the one renderer dependency (§2.2): CSP with a nonce, the token, local only, hostile
  names and content shown safely, keyboard use, 400 px with no sideways page scroll.
- Rendered Markdown never runs script, never loads anything from outside the page, and never shows raw HTML as HTML.
  Hostile content renders as text.
- A description save changes only that template's `description` and is refused if the library changed since the
  page read it, like resolve's stale-plan refusal. Templates and projects written by 0.2 still read the same.
- The CLI keeps working on a library whose descriptions span several lines.

## 4. Acceptance [PROPOSED]
- A whole `.md` file shown read-only (fragment, project file, template preview) has an Original / Preview switch.
  Preview shows headings, lists, code blocks and tables rendered. Diffs and the merge view are unchanged.
- Markdown with raw HTML, `javascript:` links, outside images and hidden characters shows no live HTML, runs nothing
  and causes no CSP violation.
- A template in the library shows its description rendered. Edit shows the raw text in an editor, and Save stores
  it as one library commit. A subscribed template offers no Edit.
- Compose takes an optional Markdown description that is stored with the new template.
- Each Compose source has a drag handle on its left. Dragging changes the order. With the keyboard, Space picks a
  source up, the arrow keys move it and Space drops it. The order sent is the order shown.
- The tests and browser checks of 0.2 still pass.
