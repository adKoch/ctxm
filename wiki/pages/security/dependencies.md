---
covers: [Cargo.toml, Cargo.lock, web/package.json, web/package-lock.json, scripts/notices/**, scripts/check-notices.sh, scripts/audit.sh, THIRD-PARTY-NOTICES]
reviewed: 2026-11-20
---
# Dependencies and licences

How a dependency is approved, pinned and noticed; the crates themselves are in `../architecture/dependencies.md`.

- **Approval:** the task that needs a crate or npm package proposes it with purpose, alternatives, transitive size,
  licence and build impact; the reviewer decides, the owner when it is impactful (ADR-012,
  `../architecture/dependencies.md`).
- **Pinning:** crates are locked in `Cargo.lock`, shared versions in `[workspace.dependencies]`; npm packages in
  `web/package-lock.json`, which Nix fetches by integrity hash (`../development/web/README.md`). Nothing is
  installed outside the locks.
- **Rule (owner, 2026-11-22, Q-O6 "Raise requirements"; `ctxm/discussions/2026-11-20-migration-and-0-8.md`):**
  the root `Cargo.toml`'s `[workspace.dependencies]` requires `libz-sys >=1.1.33` (older ones carry
  RUSTSEC-2026-0544, -0418) and `pulldown-cmark >=0.13.6` (RUSTSEC-2026-0414, -0433), the versions the 1H upgrades
  put in `Cargo.lock`. The floor sits in the manifest so a lock with an older version is refused by `--locked`. No
  check catches a tidy back to the old range while the lock still holds the fixed version; this rule keeps it.
- **Licences:** permissive only. `scripts/notices/about.toml` lists the accepted ones in preference order; a crate
  under another licence fails the notices check and goes to the owner (`../development/packaging/README.md`).
- **Notices:** `scripts/notices.sh` writes `THIRD-PARTY-NOTICES` from the locks; `scripts/check-notices.sh`, the last
  step of `scripts/check.sh`, fails when the file differs. Run `notices.sh` and commit the file after any lock
  change (`../development/scripts.md`).
- **Audit:** `scripts/audit.sh` fails when `Cargo.lock` or `web/package-lock.json` pins a package with a known
  vulnerability, offline against the advisory data `flake.lock` pins. The reviewer runs it at every review beside
  `scripts/check.sh`, the release-tester at the milestone and final tests; a finding blocks the merge
  (`.claude/rules/network-security.md` rule 12), and the dependency change that clears it is an item of its own, the
  owner's decision. It is not a step of `scripts/check.sh`. Run it after a lock change too. How it decides:
  `audit/README.md`; output and the refresh of the data: `docs/scripts.md` (The dependency audit).
