---
covers: [scripts/audit/accepted-advisories.jsonl, scripts/audit/accepted.mjs]
reviewed: 2026-11-27
---
# Accepted advisories

How the dependency audit accepts a known advisory: the rules, the list's format and where its judging and adding are (output: `docs/scripts.md`, Accepted advisories).

| Item | What it covers |
|---|---|
| `judging.md` | How an entry is judged |
| `must-not-change.md` | What a change of the list's reading must keep, and its tests |
| `adding.md` | Adding an entry, and how it lands with a refresh of the advisory data |

- **Rule (owner, 2026-11-22, Q-O5b "Add a list"; `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** the
  audit reads a reviewed list of accepted advisories, one entry per advisory with its reason; an accepted finding
  passes and is still printed as accepted, with its reason.
- **Rule (main, 2026-11-22, Q-M7 in `ctxm/plans/v0.8.md`):** an entry that matches no finding fails the audit, so
  the list never holds more than the audit finds.
- **Rule (`.claude/rules/network-security.md` rule 12; `CLAUDE.md` Security):** an entry is added or removed only by
  a reviewed change, on the owner's decision; no agent adds one inside an item.

## The list
`scripts/audit/accepted-advisories.jsonl`, in the repository beside the controls. One JSON object a line with exactly
`lock`, `package`, `version`, `advisory` and `reason`, each a text; empty lines and lines starting with `#` hold none.
The first four are spelled as the audit prints the finding (`Cargo.lock libz-sys 1.1.29 RUSTSEC-2026-0544`), plain
words only; the reason is at most 200 characters, so it is printed whole, escaped like every field.
