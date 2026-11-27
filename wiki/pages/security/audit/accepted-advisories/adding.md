---
covers: [scripts/audit/accepted-advisories.jsonl, scripts/update-advisories.sh, flake.lock]
reviewed: 2026-11-27
---
# Adding an accepted advisory

How an accepted entry is added and taken out, and which commit it lands in when the advisory comes with a refresh of the advisory data.

- **Rule (main, 2026-11-27, on the owner's delegation of 0.8's decisions; W2 point 4 in
  `ctxm/main/decisions-0.8.md`):** an accepted entry lands in the same commit as the `flake.lock` refresh that brings
  its advisory, because before that data the entry matches nothing and the audit fails. An upgrade of the flagged
  package lands first, by itself; the refresh is then committed as a change of its own, and both commits pass.
  Elsewhere `flake.lock` stays a change of its own (`.claude/rules/nix.md` rule 3).

## Adding an entry
1. The audit failed on a finding, and the owner chose to accept it over changing the dependency.
2. Copy the finding's fields from the audit's line: `Cargo.lock: vulnerable libz-sys 1.1.29 RUSTSEC-2026-0544 …`
   gives `{"lock": "Cargo.lock", "package": "libz-sys", "version": "1.1.29", "advisory": "RUSTSEC-2026-0544",
   "reason": "…"}`. The reason says why ctxm is not exposed, and cites the owner's words.
3. Run `scripts/audit.sh`: the finding is printed as `accepted` with the reason and the audit passes.
4. Commit the list, reviewed like code: in a change of its own when the advisory was already in the pinned data, with
   the `flake.lock` refresh when the refresh brought it (below).
5. When the dependency is upgraded, the entry no longer matches and the audit fails: take it out in the same change.

## Landing with a refresh
`scripts/update-advisories.sh` may bring an advisory that fails the audit (`docs/scripts.md`, Refreshing the advisory
data). Each commit must pass `scripts/audit.sh`, so:
- **Accepted:** the entry and the new `flake.lock` are one commit. The entry alone matches nothing on the old data
  (`unmatched`), and the refresh alone fails on the finding.
- **Upgraded:** upgrade the package and commit only that, leaving the refreshed `flake.lock` uncommitted (the commit
  passes on the old data, which does not know the advisory); then commit the refresh as a change of its own (it passes
  on the upgraded lock).
- **No new finding:** the refresh is a change of its own.
