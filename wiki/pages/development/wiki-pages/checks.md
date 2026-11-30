---
covers: [scripts/check-wiki.sh, scripts/lib/wiki-findings.sh, scripts/lib/tests/wiki-check.test.mjs, scripts/lib/tests/wiki-copy.mjs]
reviewed: 2026-11-30
---
# The wiki check's finders

How `scripts/check-wiki.sh` finds what a page's form does not show (a long line, a stale `covers:`, a page the code
names that is gone), and how the next check is added. The rules it checks are in `../../../guidelines.md`.

## Reading order
1. `scripts/check-wiki.sh`: the limits, `report`, the page and folder checks, then one `report_findings <finder>`
   line per finder.
2. `scripts/lib/wiki-findings.sh`: the finders, each followed by what it calls.
3. `scripts/lib/tests/wiki-check.test.mjs`, and its scratch wiki, `wiki-copy.mjs`.

## The finders
A finder is a function `list_<findings>`. It reads the checkout and prints one line per finding,
`<place>: <what is wrong>; <what to do>`, and nothing else.

| Finder | Names | Passes |
|---|---|---|
| `list_long_lines` | a prose line over 120 characters (not bytes) that has a space outside a code span | front matter, tables, headings, fenced code blocks; a line that is one code span or one word after its indent and list marker |
| `list_stale_covers` | a `covers:` entry that matches nothing; one with a `..`; a `covers:` that is not `[a, b]` on one line | `[]`; a glob (`**` crosses folders); a glob ending in `/**` whose folder holds anything |
| `list_missing_pages` | a path under `wiki/pages/` named in `CODE_PLACES` that is not there, with its file and line | a full stop after the path; a glob or placeholder (`*`, `<name>`), judged by the folder before it |

- Files are judged as the file system shows them, tracked or not. A path git ignores is there in one checkout and
  not in the next, so an entry naming one fails wherever it was not made.
- `list_missing_pages` reads whole files, not their comments alone. Test code joins such a path from parts (`PAGES`
  in `wiki-copy.mjs`), so the check does not take a seed for a stale path.

## Adding a check
`list_missing_pages` is the worked example of each step.
1. Write the finder in `wiki-findings.sh`: a subshell body that starts at `$REPO_ROOT`, output sorted under
   `LC_ALL=C`, its helpers below it. A limit is a `readonly` of `check-wiki.sh`, passed as the argument.
2. Add `report_findings list_<findings>` to `check-wiki.sh`.
3. Add its cases to `wiki-check.test.mjs`: `makeWikiCopy` (a copy that passes), `writePage` (a page with the
   `covers:` and body given), `runWikiCheck`, and `failedWith` for the whole output. One test names what it finds,
   one what must pass; show that the first fails without the finder.
4. Run `scripts/check-wiki.sh` and fix what it finds before the check lands: it is a step of `scripts/check.sh`.
5. Name the check in `../../../guidelines.md` (Checks) and in the script's row of `docs/scripts.md`.

## What must not change
- A finder only prints. `report` alone counts problems, and only `check-wiki.sh` ends the check.
- A finder that could not read its files fails, and `report_findings` then ends the check: no `|| true` on a
  `find` or `grep`, so nothing unread passes.
- Text is matched and sorted as bytes (`LC_ALL=C`), so a host's locale changes no result.
- A line or path passes by its form, never by a list of exempt pages.
- A place added to `CODE_PLACES` is added to `CODE_FOLDERS` of `wiki-copy.mjs`, which the each-place test reads.
- The test rules of `../../testing/script-tests/README.md` hold: a test changes only its scratch copy.
