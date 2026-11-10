---
release: v0.5.0-rc.1
plan: records/transition/release-management/v0.5-plan.md
requirement: REQ-005
commit: tag v0.5.0-rc.1 on 9be63ba (final testing on 2f7d7e0; TSK-112 version and TSK-123 install option check merged after it, both reviewed; later commits are records only)
status: accepted
approved_by: adam koc (chat, 2026-11-10 — "Approve")
---

# Release candidate v0.5.0-rc.1: ready for the owner's own projects

What it is: you can now move your own projects onto ctxm (REQ-005).

- **JSON merge:** `.claude/settings.json`, `.mcp.json` and other `.json` targets merge by key instead of being replaced
  whole (ADR-020).
  - `json-merge` (the default for `.json`) keeps your value when both sides set the same key differently.
  - `json-override` lets the template's value win.
  - Arrays take the template's missing entries, with no duplicates.
  - `ctxm update` merges per key and keeps your local edits. A clashing edit to the same key is a conflict, resolved
    with `ctxm resolve`.
  - `ctxm unapply` takes the template's keys and entries out and keeps yours.
  - The file keeps its key order and indentation.
- **Folder add:** `ctxm template add <name> <folder>` adds every file of a folder in one library commit.
  - Each file is targeted at its path inside the folder.
  - Each file gets its format's default merge type, else `--merge-type`, else `replace`.
- **Install:** `scripts/install.sh [folder]` builds ctxm and puts it in `~/.local/bin` (or the folder you give).
  - It names an earlier `ctxm` on your `PATH` that would run first.
  - `nix profile add .#ctxm` and `nix run .# -- …` also work.
- **Wiki check:** a page with no one-sentence summary is now an error.
- **Merge safety (TOML and JSON):** an update never reports a clean result where it found a conflict. Random-input
  stress tests ("probes") found three TOML flaws and one JSON flaw along the way, and all four are fixed.

## Scope
- **Tasks:**
  - TSK-105..111: the plan's tasks.
  - TSK-112: the version.
  - TSK-113..123: corrections and fixes found in review and testing.
    - Your choices: TSK-116 and TSK-117 (install names an earlier ctxm; a missing path is named), TSK-119, TSK-120
      and TSK-122 (TOML merge fixes), TSK-123 (`install.sh --help`).
    - On standing approval: TSK-113, 114, 115, 118 and 121.
- **Milestones:** two, both passed with no defects.
- **Final testing:** on 2f7d7e0, passed. One finding was settled as not a defect (see the decisions).
  TSK-112 and TSK-123 merged after it: the version, and the install script's option check. Both were reviewed; the
  checklist below covers them.
- **Review:** every task was merged after review PASS, each in round 1 or 2.

## Results
- `scripts/check.sh`: all six steps `ok`, about 53 s.
- Final testing ran:
  - the full end-to-end tier;
  - the web editor's JSON merge types, driven in headless Chrome;
  - the earlier releases' browser drivers;
  - `journey.sh` and `scenarios.sh`;
  - the install script in temporary folders.
  It found no CSP violations.
- Stress tests: 300,000 random TOML and 200,000 random JSON update cases gave no wrong or hidden-conflict results.
- Binary: 7,935,064 bytes; 0.4.0 was 7,844,952. The source archive is `ctxm-0.5.0-source.tar.gz`.
- The API contract is at 0.4.0 (you approved it in this release); it adds the JSON merge types and warnings.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Everything builds and passes | `scripts/check.sh` | six steps `ok`, under 5 min |
| 2 | Install | `scripts/install.sh`, then from another folder `ctxm --version` | it prints the folder and whether it is on your `PATH`; `ctxm 0.5.0` |
| 3 | Install help | `scripts/install.sh --help`, then `scripts/install.sh --target x` | the usage, nothing built; the second exits 1 naming `--target`; no new folder |
| 4 | Nix | `nix run .# -- --version` | `ctxm 0.5.0` |
| 5 | Settings merge | A template with `.claude/settings.json` holding `permissions.allow` `["Bash(git status)"]` and a hook; your project's settings with its own `allow` entry and `"model"`; `ctxm apply` | your entry and `model` stay, the template's entry and hook are added, nothing twice, your indentation and key order kept |
| 6 | Who wins | The same with a different `"model"` in the template: once with no merge type, once with `--merge-type json-override` on `template add` | json-merge: yours stays; json-override: the template's |
| 7 | Update keeps your edits | Edit a value in your settings, change another key in the template, `ctxm update` | both changes are there |
| 8 | Conflict | Change the same key in both, `ctxm update`, then `ctxm status` | conflict markers around that key; `conflicted`; `ctxm resolve` marks it done after you edit |
| 9 | Unapply | `ctxm unapply` | the template's keys and entries are gone; yours stay |
| 10 | Folder add | `ctxm template add base ~/projects/ai-directives` (or any folder), then `ctxm show base` | one new library commit; every file listed with its target and merge type; files that can run code are marked `!! CAN RUN CODE` in the add output |
| 11 | Web editor | `ctxm serve` → open a template with a `.json` file → **Edit template** | the merge type choice offers `json-merge` and `json-override`; `.claude/settings.json` is marked CAN RUN CODE |
| 12 | A second template | Apply a different template to a project that already has one | refused, pointing to joining templates |

## Important decisions and trade-offs
- **Your choices in this release:**
  - Arrays merge by union; two merge types as for TOML; `json-merge` is the default for `.json` (ADR-020).
  - One template per project stays; combine by joining templates.
  - Folder add from the CLI; a file whose format has no default merge type gets `replace`.
  - Install by a script into `~/.local/bin`, plus `nix profile` and `nix run`.
  - API contract 0.4.0.
  - A missing page summary fails the wiki check.
  - The fixes TSK-116, 117, 119, 120, 122 and 123 went into 0.5.
  - Later: whitespace lost in a TOML item taken from the template; the probe tools stay under `agents/`.
- **No new dependency for JSON.** ctxm has its own strict JSON parser that remembers where each value sits. It edits the file
  in place, so untouched bytes stay exactly as they were. A library such as `serde_json` would rewrite the whole file.
  Duplicate keys and nesting deeper than 128 levels count as invalid JSON.
- **Invalid JSON is left alone:** if either side is not valid JSON, the file is not changed and a warning names it.
- **A conflict that cannot be marked per key** falls back to the line merge. If that would come out clean, the whole
  file becomes one conflict instead, with your version unchanged inside it. A conflict can never turn into a silent
  clean result.
- **A conflict leaves a `.json` file that is not valid JSON** until you resolve it; the markers show where.
- **Folder add takes every file**, at any depth, OS clutter such as `.DS_Store` included. A symbolic link, a special
  file, a name that is not UTF-8, or an empty folder refuses the whole folder.
- **A single-file add equal to an existing entry is now refused** (it used to be accepted as a no-op).
- **CAN RUN CODE marks show in the `template add` output**, not in `ctxm show`. TSK-109's task text said `show`;
  REQ-005 asks for marks "as with a single add", and `show` has never printed marks. If you want marks in `show`
  too, that is a new change.
- **Install** names an earlier `ctxm` on your `PATH`, with its version. It creates the folder only after a
  successful build, and a link to the installed ctxm does not count as another ctxm. A folder whose name starts with
  `-` is given as `./-name`.

## Not covered / known limits
- **TOML formatting:** when an update takes an item from the template, its spacing can be lost (`env= {`). No value
  changes. This is left for a later release, as you chose.
- **Browsers:** Chrome only, not Firefox or Safari.
- **Formats:** no `.jsonc`, YAML, INI or properties (REQ-005 §2a).
- **Several templates per project:** still refused (§2.2).
- **Platforms:** aarch64 and a clean-system container run were not repeated for 0.5.

## For 0.6 (not part of this RC)
- Wiki work proposed by the librarian:
  - Free the five folders at the 10-item limit (`proposed/wiki-free-full-folders-0.6.md`).
  - Re-check the pages last reviewed in October, in two batches (`proposed/wiki-recheck-stale-pages-a.md`, `-b.md`).
- A possible rule for you: a maximum line width for wiki pages.

## Owner decision
Approve → tag `v0.5.0`. Changes → fix tasks → `v0.5.0-rc.2`.

## Acceptance log
- 2026-11-10: the owner approved v0.5.0-rc.1 ("Approve"). Tagged `v0.5.0` on 9be63ba (the rc.1 commit) and pushed.
