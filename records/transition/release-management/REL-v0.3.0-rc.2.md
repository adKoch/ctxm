---
release: v0.3.0-rc.2
plan: records/transition/release-management/v0.3-plan.md
requirement: REQ-003
commit: 32c9339
status: accepted
approved_by: adam koc (chat, 2026-11-01 — "approved", confirmed as "Both": accept v0.3.0-rc.2 and approve REQ-004)
---

# Release candidate v0.3.0-rc.2: Markdown preview, composing per source, descriptions, a new font

What it is: the web UI of 0.2 with the six parts of REQ-003.
- **Markdown preview:** a Markdown fragment has an Original / Preview switch.
- **Descriptions:** a template's description shows rendered as Markdown and can be edited. Each save is one library
  commit.
- **Compose:**
  - each source is ordered by a ⋮⋮ drag handle, or by the keyboard;
  - each source has its own "Follow source template changes" toggle, in place of the link/copy choice;
  - a new template can carry a description.
- **Font:** the UI uses Geist and Geist Mono, served by ctxm itself.
- **Reading width** (new in rc.2, your feedback on rc.1, REQ-003 §2.7): rendered Markdown keeps paragraphs, lists and
  headings to about 80 characters per line, left-aligned; tables and code blocks keep the full width.

The CLI is unchanged, apart from reading multi-line descriptions.

## Scope
- **Tasks:** TSK-068..080. TSK-075 is the version change; TSK-076..079 are behaviour-neutral corrections found in
  review; TSK-080 is the rc.1 feedback fix.
- **Milestones:** two, each tested and passed with no defects. All tasks were merged after review PASS.
- **Final testing:** passed on be47e29 with no defects. The rc.2 retest on d15af09 passed with no defects:
  check.sh, every browser driver on the packaged 0.3.0 binary, the CLI scripts, and the reading width at 1900, 1280
  and 400 px, light and dark (longest line 77 characters).

## Results
- `scripts/check.sh`: all six steps ok, about 1 m 20 s.
- The 0.3 browser drivers ran through a packaged `ctxm serve`, light and dark, at 400, 1280 and 1900 px: fonts, the
  Markdown preview, Compose, descriptions, and a keyboard-only compose. Each passed. So did the 0.2 drivers, and the
  CLI journey and scenarios scripts on the packaged binary. There were no CSP violations.
- Binary: 7,464,024 bytes; 0.2.0 was 7,160,920. The difference is the fonts (about 53 KB) and the Markdown renderer.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Everything builds and passes | `scripts/check.sh` | six steps `ok`, under 5 min |
| 2 | The release binary | `nix build .#ctxm`, then `result/bin/ctxm --version` | prints `ctxm 0.3.0` |
| 3 | The CLI | `tests/e2e/release/journey.sh result/bin/ctxm`, then `tests/e2e/release/scenarios.sh result/bin/ctxm` | each line `ok`, exit 0 |
| 4 | The font | `result/bin/ctxm serve`, open the printed URL, look at any screen | text in Geist, paths, code and editors in Geist Mono |
| 5 | Markdown preview | Library → a template → a `.md` fragment → **Preview** | headings, lists, code, tables and links rendered. **Original** shows the text as before. A non-Markdown file has no switch |
| 6 | A description | Open a template → **Edit** its description → change it → **Save** | it shows rendered. One new commit in the library (`git -C ~/.local/share/ctxm/library log -1`). The Library list shows its first line |
| 7 | A stale save | Open a template, change the library elsewhere (or save from a second tab), then Save | refused as "library changed", your text kept in the editor |
| 8 | Compose by drag and keyboard | Compose → add three sources → drag one by its ⋮⋮ handle. Then Tab to a handle and press Space, an arrow and Space; Escape cancels | the order changes as shown, and the stored template keeps that order |
| 9 | Follow per source | Turn on "Follow source template changes" for some sources and store. Change a followed and a copied source in the library, then open the new template's preview | only the followed source's change shows. The copied one is listed in `forked-from` |
| 10 | A clash | Compose with a copied and a followed source that set the same variable or the same file | refused, and the message names both sources. Nothing is stored |
| 11 | Narrow and dark | About 400 px wide, then switch the system to dark | everything readable, no sideways scroll |
| 12 | Reading width (rc.2) | On a wide window, open a long `.md` fragment's **Preview** and a template with a long description | text lines stop at about 80 characters, left-aligned; a wide table or code block still uses the full width |

## Important decisions and trade-offs
- **Follow per source** (ADR-017, amending ADR-003). This is your choice: the toggle is off by default, and clashes
  are refused.
  - One template may mix linked and copied sources, kept in the order shown.
  - A copied and a followed source that clash are refused. This means the order on screen always decides the
    result, and no hidden "own entries win" rule applies.
  - Templates made by 0.1 and 0.2 are unchanged.
- **The page's first runtime library** (ADR-018, amending REQ-002 §3). This is your choice of a vetted renderer.
  - markdown-it runs with raw HTML off, and only http, https and mailto links are allowed. Images show as their alt
    text.
  - Its output is then rebuilt from a strict allowlist and inserted without `{@html}`.
  - About 100 KB in the page. The reviewer accepted it under ADR-012.
- **Bundled fonts** (ADR-018). This is your choice: Geist and Geist Mono.
  - They are Latin, upright woff2 files from two Fontsource packages, under the SIL OFL 1.1. The license is in
    THIRD-PARTY-NOTICES.
  - ctxm serves them itself, so the CSP is unchanged. If a font fails, the system fonts take over.
- **Descriptions are a new write.**
  - A save is one library commit, and only the template's `description` changes; every other byte of
    `template.toml` is kept.
  - A save is refused when the library moved since the page read it, when the name is unknown, or when you have
    unsaved edits to that file.
  - Compose and save write a description the same way.
- **The API contract is now 0.2.0.**
  - Compose takes `sources: [{ template, follow }]`; the old single choice is refused.
  - There is a new `POST /templates/description`.
  - A template name that git cannot store (e.g. one with a `.git` part) is `400 invalid-name` on every template
    operation.
- **Subscriptions are not built yet** (ADR-005). Every template today is local and editable. "A subscribed template
  offers no Edit" will apply once subscriptions exist.

## Not covered / known limits
- Browsers: tested in Chrome only (not Firefox or Safari). Themes were tested by emulation, not a real OS switch.
- A screen reader in browse mode (NVDA, JAWS) cannot pick up a Compose source with Space or Enter. The user must
  switch to focus mode. This is recorded in wiki/pages/web-ui/compose.md; it would be a new task if you want it.
- Leaving Compose or a description editor without saving drops the draft without a warning, as in 0.2.
- The Markdown preview shows a NUL character as `�` (CommonMark). Original shows it exactly.
- aarch64 and a clean-system container run were not repeated for 0.3.

## For you to decide (not part of this RC)
- **Wiki rule proposal** (librarian): each wiki page opens with a one-sentence summary, and a page that reaches the
  600-word limit is split at its next change before any fact is trimmed. Twice this release, trims to stay under
  the limit dropped useful facts.
- **Optional:** screen-reader pick-up by click in Compose, as a later task.

## Owner decision
Approve → tag `v0.3.0`. Changes → fix tasks → `v0.3.0-rc.2`.

## Acceptance log
- 2026-11-01: approved by the owner ("approved", confirmed "Both"); tagged `v0.3.0` on the rc.2 commit.
