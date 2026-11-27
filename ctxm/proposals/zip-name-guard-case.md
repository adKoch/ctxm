# zip-name-guard-case
Proposed by: foundation-worker, task `REQ-012-2G-audit-followups` (submission, 2026-11-27).

Proposed: a case or removal for the `nameEnd <= archive.length` guard in `scripts/audit/zip-files.mjs`, because no
test fails without it (a cut name in the archive's last entry would otherwise be read as a record's name); it changes
no behaviour.
