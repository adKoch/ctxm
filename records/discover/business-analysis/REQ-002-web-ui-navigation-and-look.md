---
id: REQ-002
title: Web UI — real navigation, a consistent look, finding things quickly
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-10-31 — "approved")
release: 0.2
---

# REQ-002 — Web UI navigation and look

Source: the owner's question on 2026-10-31, "can we make the served app somehow preetier and easier to navigate?",
and the owner's choices the same day. Items marked **[DECIDED]** are the owner's answers, quoted. Items marked
**[PROPOSED]** are the Leader's proposals, which the owner approves with this record.

## 1. Problem
The web UI of 0.1 (`ctxm serve`) is plain HTML with little styling. The menu is three grey buttons and a "Back"
button. The address never changes, so the browser's back button, reload and bookmarks all lose your place.

## 2. Scope [DECIDED: "Real navigation, Visual design, Find quickly"; release "0.2 (Recommended)", 2026-10-31]
1. **Real navigation** (owner's choice, as offered): "Every screen gets its own address, so browser back/forward,
   reload and bookmarks work and the 'Back' button goes. A breadcrumb shows where you are (Projects › game ›
   CLAUDE.md). A sidebar holds Library, Projects and Compose, with the current page highlighted."
2. **Visual design** (owner's choice, as offered): "One consistent look: spacing, type scale, cards, coloured status
   badges (conflicted, modified, unchanged), proper buttons. Light and dark follow the system setting. Hand-written
   CSS with no new dependency, which the page's security policy also prefers."
3. **Find quickly** (owner's choice, as offered): "A filter box on Library and Projects, plus keyboard shortcuts to
   jump between pages."
4. **Width and long lines** (owner, 2026-10-31, trying the 0.2 build: "There is weirdly big margins"; choices as
   offered): "Full width (Recommended)" — "Sidebar stays at the left edge and the content fills the rest of the
   window. Code, diffs and merge views get all the space; lists and cards spread out." Long lines in the
   fragment/file viewer: "Wrap" — "Long lines wrap inside the viewer; line numbers stay per real line."

Not chosen: an overview start page of what needs attention (may come later).

## 3. Constraints [PROPOSED]
- The security of 0.1 stays as it is: the CSP with a nonce (no inline script or style, nothing loaded from outside the
  page's origin, no web fonts from a CDN), the per-start token, Host/Origin checks.
- The token never appears in a screen's address once the page has read it, so no address you bookmark, copy or keep
  in history carries it. Reloading a screen's address keeps you on that screen as long as the server and tab are the
  same; a new server start needs the new address it prints.
- No new runtime dependency in the page. Development tools follow ADR-012.
- Hostile names and content are still shown safely, as in 0.1 (escaped, marked, never interpreted).
- Every screen remains usable with the keyboard alone, and shortcuts never fire while you type in a field or editor.
- Works in a desktop window and down to a narrow window (about 400 px) without horizontal scrolling of the page.
- The UI still writes only what 0.1 writes (compose a template, resolve a conflict).

## 4. Acceptance [PROPOSED]
- Every screen of 0.1 (library, template, compose, projects, project, local diff, incoming changes, merge view) has its
  own address. Back/forward move between them, and reload returns to the same screen.
- The sidebar and breadcrumb are on every screen; the current page is highlighted.
- File states show as coloured badges that also carry their word (not colour alone); light and dark both read well.
- Typing in the filter box narrows the template or project list as you type; shortcuts reach each sidebar page and the
  filter, and a list of them is one key away.
- The tests and the browser check of 0.1 still pass, with no CSP violation.
