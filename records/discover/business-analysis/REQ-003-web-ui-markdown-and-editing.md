---
id: REQ-003
title: Web UI — Markdown preview, draggable sources with per-source follow, template descriptions, new font
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-10-31 — "approved")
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
4. **Follow per source:** "let's have copy/link be internal modes. On interaction let's have a flag of "Follow source
   template changes" with toggle on each source entry." Today Compose joins all sources one way, chosen with the
   "by link" / "by copy" radio buttons (ADR-003).
5. **Font:** "can you propose using some more modern or pleasant font?" Today the page uses the system font stack,
   which on the owner's Linux is DejaVu Sans and DejaVu Sans Mono.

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
5. **Follow per source** (§1.4): the "by link" / "by copy" choice leaves the screen. Each source has a "Follow source
   template changes" toggle. On means the source is joined by link, off means by copy. A template may mix both.
   - Default: "Off": "New sources are copied (today's "by copy"); turn it on to follow."
   - Clashes: "Refuse clashes": "If a copied and a followed source set the same variable or the same fragment and
     target, Compose refuses and names the clash."
   - Mixing link and copy in one template amends ADR-003 (a template was joined one way), so a new ADR records it.
6. **Font** (§1.5): "Geist + Geist Mono", chosen from Inter + JetBrains Mono (recommended), IBM Plex and system fonts
   only. Offered as: "Vercel's modern geometric family, crisp and compact. OFL 1.1." The fonts are bundled into the
   binary and served by ctxm itself (Latin subsets, woff2), because the CSP allows no CDN. Their OFL text joins the
   third-party notices.

7. **Reading width of rendered Markdown** (owner, 2026-11-01, accepting v0.3.0-rc.1: "Now the text of the preview can
   be a bit harder to read because it can be infinitely wide. Are there some easy quick fixes for this?"; choices as
   offered): "Cap text, left-aligned (Recommended)": "Paragraphs, lists and headings stop at about 80 characters per
   line and stay aligned with the page's left edge; wide tables and code blocks may use the full width. Original,
   editors and diffs unchanged." When: "In 0.3 as rc.2 (Recommended)".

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
- Compose has no link/copy choice. Each source has a "Follow source template changes" toggle, off when added.
  - Followed sources follow later changes of their template; the others are copied and recorded as forked.
  - A template may mix both, with entries in the order shown.
  - A clash between a copied and a followed source (the same variable, or the same fragment and target) is
    refused, and the message names the clash.
  - The CLI and templates made by 0.2 still work.
- Each Compose source has a drag handle on its left. Dragging changes the order. With the keyboard, Space picks a
  source up, the arrow keys move it and Space drops it. The order sent is the order shown.
- The UI text uses Geist and code, editors and paths use Geist Mono, on every screen and in both themes, with no
  request outside the page and no CSP violation. The system fonts are the fallback if a font file fails to load.
  The contrast test still passes, and the notices list the fonts with their license.
- The tests and browser checks of 0.2 still pass.
