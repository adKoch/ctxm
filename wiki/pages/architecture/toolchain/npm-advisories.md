---
covers: [nix/advisories.nix, flake.lock]
reviewed: 2026-11-22
---
# The npm advisory database

How `npmAdvisories` turns the advisory data into the database osv-scanner reads, and what its build refuses.

`npmAdvisories` (`nix/advisories.nix`) builds osv-scanner's database: every advisory under `advisories/` naming an
npm package, zipped unchanged as `osv-scanner/npm/all.zip` (12 MB). The build fails on a file that is not a
plain-named regular file, is not JSON or does not hold exactly one object, on a selected file left unzipped, and on an
empty selection, naming the file or with jq's message; text from the source is printed only through the name
allowlist. An npm advisory whose fields moved is taken for another ecosystem's and left out without a sign. `jq` and
`zip` build it (owner, same record: "Yes, jq and zip").

Only `jq` is in the shells: `scripts/update-advisories.sh` reads the lock with it, and the metrics collector and the
library's check will (`README.md`). `zip` is in no shell.
