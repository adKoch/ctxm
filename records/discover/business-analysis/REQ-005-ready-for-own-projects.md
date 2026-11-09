---
id: REQ-005
title: Ready for the owner's own projects — JSON merge, folder add, install
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-09 — "Approved")
release: 0.5
---

# REQ-005: Ready for the owner's own projects

Source: the owner on 2026-11-07: "is there anything missing in this tool before it could be used live?" Then, on
2026-11-09: "I meant more like me using it now for my own projects." Then: "Draft REQ-005".

## 1. Problem
0.4 can apply, update and unapply Markdown, TOML and text templates. Four things stop the owner from moving their own
projects onto ctxm:
1. **No JSON merge.** `.claude/settings.json` and `.mcp.json` (permissions, hooks, MCP servers) can only be
   `replace`d or `skip-if-exists`. A template cannot add a permission or a server to what a project already has, and a
   local edit to these files conflicts with any update as a whole file. ADR-006 lists JSON as "later".
2. **One template per project.** A second, different template is refused (Leader decision in 0.1, v0.1-plan). Mixes
   such as base + nix + gamedev must first be joined into one template.
3. **Adding files one by one.** `ctxm template add` takes one file per command and per commit. Moving an existing
   set of files (e.g. `~/projects/ai-directives`) into the library is slow.
4. **No install.** The binary is only in `result/bin/ctxm` after `nix build`; nothing puts it on the `PATH`.

## 2. Decisions [DECIDED, owner, 2026-11-09, choices as offered]
1. **JSON arrays:** "Union (Recommended)": "Add the template's entries that are missing, no duplicates. Fits
   permissions.allow lists." Objects merge by key, deep. Not chosen: append, replace, a per-fragment choice.
2. **Several templates per project:** "Keep joining for now (Recommended)": "One template per project stays; combine
   by joining templates. Keeps 0.5 small; revisit after real use."
3. **Bulk add:** "CLI folder add (Recommended)": "ctxm template add <name> <folder>: every file, same relative target,
   merge type by format, one commit." Not chosen: a web UI import, nothing in 0.5.
4. **Install:** "script to build it and put it into path/bin" (the owner's own words) and "nix profile
   (Recommended)": "Document nix profile install from the flake; a flake app for nix run." Not chosen: home-manager
   and NixOS modules.
5. **0.5 carry-overs (already agreed for 0.5, REL-v0.4.0-rc.1):** the missing wiki page summary becomes an error in
   `scripts/check-wiki.sh`; the librarian frees the full wiki folders and splits the long pages.

## 2a. Leader's proposals [PROPOSED — the owner may change them]
- JSON with comments (`.jsonc`) and YAML are not in 0.5; plain `.json` only.
- The install script asks for or takes the target folder (default `~/.local/bin`, already on the owner's `PATH`),
  and replaces an older `ctxm` there.

## 3. Constraints [PROPOSED]
- History, 3-way update and unapply work for JSON as for the other formats: local edits are kept per key, conflicts
  are flagged per key and never silently overwritten, unapply gives the original back with local edits kept where
  they merge.
- A JSON file ctxm writes keeps its key order and its indentation; only changed keys move in the diff.
- Invalid JSON (in the library or the project) is refused per file with a named error, as invalid TOML is (TSK-007).
- `.claude/settings.json`, `.mcp.json` and other files that can run code stay marked "CAN RUN CODE" in the review
  (ADR-008).
- Every JSON merge type comes with golden vectors in `tests/vectors/json/`.
- Projects, `.ctxm/` histories and libraries from 0.1–0.4 stay readable; existing commands keep their behaviour.
- Linux, offline, one static binary (ADR-009).

## 4. Acceptance [PROPOSED]
- A template adds a permission to a project's existing `.claude/settings.json` and a server to its `.mcp.json`; the
  project's own entries stay, and an entry already in an array is not added twice. A later template change arrives by
  `ctxm update` with my local edits kept, and a clashing edit to the same key is shown as a conflict.
- `ctxm unapply` takes the template's keys and array entries out of those files and keeps mine.
- `ctxm template add <name> <folder>` adds every file of the folder in one library commit, each targeted at its path
  relative to the folder, with a merge type chosen by its format; `ctxm show` lists them. A file that can run code is
  marked as with a single add.
- One script builds ctxm and puts it in a `bin` folder on my `PATH`; `nix profile install` from the flake and
  `nix run` also work as documented. Afterwards `ctxm` runs from any folder.
- Applying a second, different template is still refused, pointing to joining templates.
- Hostile names and content stay safe; the tests and checks of 0.4 still pass.
