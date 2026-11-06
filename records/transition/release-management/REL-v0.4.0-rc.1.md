---
release: v0.4.0-rc.1
plan: records/transition/release-management/v0.4-plan.md
requirement: REQ-004
commit: tag v0.4.0-rc.1 (code as tested in final testing round 2 on 1e9f2bd; later commits are records only)
status: accepted
approved_by: adam koc (chat, 2026-11-06 — "ok approved")
---

# Release candidate v0.4.0-rc.1: templates written from scratch

What it is: ctxm can now create and edit a template itself, with no source templates and no hand-written
`template.toml` (REQ-004). Each save is one library commit.

- **CLI:**
  - `ctxm template new <name> [--description …]` creates a template.
  - `ctxm template add <name> <file> --target … --merge-type … [--as …]` adds a file from a path you name.
- **Web UI:**
  - Library → **New template**, and **Edit template** on any local template's Entries card.
  - Files have a target, a merge type, `render`, and content written in the editor, with Preview for `.md`.
  - Variables and their defaults are set on the same screen.
- **Before saving:** each file that can run code is marked, and a draft the save would refuse says so while you type.
- **Unsaved changes:** Compose, a description editor and the template editor ask before you leave them with unsaved
  changes.
- **Wiki rule:** each page opens with a one-sentence summary. A page at the word limit is split before any fact is
  trimmed.

## Scope
- **Tasks:**
  - TSK-081..088: the plan's tasks; TSK-088 is the version.
  - TSK-089..101 and TSK-103..104: corrections and fixes found in review and testing. TSK-093 (the draft check) and
    TSK-101 (merge-type refusal) are your choices.
  - TSK-102: canceled.
- **Milestones:** two, each tested.
  - Milestone 1 passed with no defects.
  - Milestone 2 found one minor defect, DEF-004, which is fixed and closed.
- **Final testing:**
  - Round 1, on 1238aca, found one minor defect, DEF-005, which is fixed and closed.
  - Round 2, on 1e9f2bd, passed with no open defects.
- **Review:** every task was merged after review PASS.

## Results
- `scripts/check.sh`: all six steps `ok`, about 2.5 min.
- Round 2 ran on the packaged 0.4.0 binary in Chrome, at 400 / 1280 / 1900 px, light and dark, with no CSP violations:
  - the browser drivers of 0.2, 0.3 and 0.4: the editor, refusals, the leave question, hostile names and content, a
    keyboard-only create;
  - the CLI scripts `journey.sh` and `scenarios.sh`.
- Binary: 7,844,952 bytes; 0.3.0 was 7,464,024. The source archive is `ctxm-0.4.0-source.tar.gz`.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Everything builds and passes | `scripts/check.sh` | six steps `ok`, under 5 min |
| 2 | The release binary | `nix build .#ctxm`, then `result/bin/ctxm --version` | prints `ctxm 0.4.0` |
| 3 | The CLI scripts | `tests/e2e/release/journey.sh result/bin/ctxm`, then `tests/e2e/release/scenarios.sh result/bin/ctxm` | each line `ok`, exit 0 |
| 4 | A template from the CLI | `ctxm template new notes --description "My notes"`, then `ctxm template add notes ./CLAUDE.md --target CLAUDE.md --merge-type markdown-merge` | each prints the commit; `git -C ~/.local/share/ctxm/library log -2` shows two commits; `ctxm templates` lists notes |
| 5 | Code is marked | `ctxm template add notes ./some-script.sh --target .claude/hooks/check.sh --merge-type replace` (an executable script) | the file line is followed by `!! CAN RUN CODE: …`, as `ctxm apply` marks it |
| 6 | A bad merge type is refused | `ctxm template add notes ./x.md --target x.md --merge-type append` | exit 1: "the markdown handler does not support the merge type `append`; nothing was written" |
| 7 | New template in the web UI | `result/bin/ctxm serve`, open the printed URL → Library → **New template**: name, description, a `.md` file with Preview, a script file, a variable → **Save** | the script is marked CAN RUN CODE before Save; one new commit; the template's page opens |
| 8 | Edit, including your own hand-made templates | Open `leader` → **Edit template** (on the Entries card) → change a file's text → **Save** | one commit; the changed file is written under `local/fragments/leader/`; the original under `team/` is untouched |
| 9 | A refused save keeps your work | Open the editor, then change the library elsewhere (or save from a second tab), then Save | refused as "library changed"; everything you typed stays |
| 10 | Variables | In the editor, add a variable `1st`, then rename it `team`, set a default, Save, and `ctxm apply` a template that uses `{{ team }}` | `1st` is refused under the field before Save; `team` is stored and fills in on apply |
| 11 | Leaving with unsaved changes | Type in the editor, Compose or a description, then click the sidebar, press Back, or reload the tab | asks "leave without saving?"; **Stay** (focused, Esc) keeps the text; **Leave without saving** goes |
| 12 | Narrow and dark | About 400 px wide, system dark, a template with a very long name and variable | everything readable and wrapped; no sideways scroll |

## Important decisions and trade-offs
- **Your choices in this release:**
  - The API contract is now 0.3.0. It adds four operations and keeps the old ones as they were:
    - read a template for editing (`GET /templates/edit`);
    - create a template (`POST /templates/new`);
    - save a template (`POST /templates/edit`);
    - check a draft without saving (`POST /templates/check`).
  - Code marks before saving come from that check, so they follow the same rule as the save and as `ctxm apply`.
  - A save refuses a merge type its file's format cannot use (TSK-101). Templates you already stored still read and
    apply as before.
  - **Edit template** stays on the Entries card.
  - A missing page summary becomes a check error from 0.5.
- **Where files go** (ADR-019):
  - A template's own files live under `local/fragments/<name>/`.
  - A hand-made template's file outside that folder stays where it is. When you change its content in the editor, the
    new version is written under the template's folder, and the original is left untouched.
  - A file is removed only when it is under the template's folder and no other template uses it.
- **No save changes another template.** A new file inside a folder that another template uses is refused, in the core
  and in `ctxm template add`.
- **`ctxm template add` never changes another entry.** A file on a path the template already has, or inside one of its
  folder entries, is refused. Change it in the web editor instead.
- **What the draft check cannot see:** your own uncommitted edits in the library's files. Only the save refuses those,
  and the editor keeps your draft when it does.
- **The leave question and Back/Forward:** after Back or Forward, **Stay** adds the current screen to the history
  again. A page cannot tell Back from Forward, so a screen can appear twice after Forward.
- **Variable names are checked on the page** with a copy of the core's rule, so the field shows the reason while you
  type. The two copies are kept in step by hand. A refused name is shown escaped; the page's form differs slightly from
  the server's, since it leaves `"` and `\` as they are.
- **Long text at 400 px:** variable lists, error messages and the editor's refusal note now wrap long names.

## Not covered / known limits
- **Browsers:** tested in Chrome only, not Firefox or Safari. Themes were tested by emulation.
- **Hook targets:** a file under `.claude/hooks/` is marked CAN RUN CODE only when it is a script, an executable or
  `.claude/settings.json`. This is the same rule as `ctxm apply`; for example, `.claude/hooks/x.json` is not marked.
- **Names:** a template name with a space is accepted, as Compose accepts it.
- **The test stub** for the web UI does not refuse an unsupported merge type; only the real server does. This only
  affects the development stub, not the shipped app.
- **Screen readers:** a screen reader in browse mode still cannot pick up a Compose source with Space or Enter (from
  0.3).
- **Platforms:** aarch64 and a clean-system container run were not repeated for 0.4.

## For 0.5 (not part of this RC)
- Make the missing-summary warning in `scripts/check-wiki.sh` an error (your decision).
- Wiki: free the full folders and split the long pages (proposed by the librarian).

## Owner decision
Approve → tag `v0.4.0`. Changes → fix tasks → `v0.4.0-rc.2`.

## Acceptance log
- 2026-11-06: approved by the owner ("ok approved"); tagged `v0.4.0` on the rc.1 commit (57b21a2).
