# The audit's controls

Seeded locks `scripts/audit.sh` scans before the project's own, each pinning one package with a long-known advisory.
A tool that does not find it has no usable advisory data, and the audit fails instead of passing on nothing.
`scripts/update-advisories.sh` scans them too, on the new data before it installs it, and keeps the old lock when
one is not found. They are read without the accepted-advisory list, and the list cannot name them
(`../accepted-advisories.jsonl`). The rows here match `AUDIT_CONTROLS` in `scripts/lib/advisories-scan.sh`.

| File | Read as | Pins | Must be found |
|---|---|---|---|
| `crates.lock` | a `Cargo.lock`, by `cargo-audit` | `time` 0.1.43 | RUSTSEC-2020-0071 |
| `npm.json` | a `package-lock.json`, by `osv-scanner` | `lodash` 4.17.20 | GHSA-35jh-r3h4-6jhm |

They are named so that no other tool takes them for a lock of the project; nothing installs from them.
