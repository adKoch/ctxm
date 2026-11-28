# A8-followups' inspection nits (library)
From inspector, task `AD-REQ-009-A8-followups` (round 1; merged 467bd66), verbatim in
`ctxm/tmp/AD-REQ-009-A8-followups/inspection-r1.md`:
1. `docs/metrics-format.md:240-241`: the paragraph was not reflowed after the insertion.
2. `tests/metrics/support/project.jq:18-19` and the header of `locks.sh:2` no longer match the new text form.
3. `lock-formats.test.sh:152-153`: the `catches:` line's "cut" reads as truncation; it means "measured in characters".

Proposed (inspector): "cap the size of the lock or the number of templates it lists. A name is now capped at 255 bytes,
but `applied_order` joins any number of templates into the one `templates` field of every `tasks.csv` line.
`project.sh:76` slurps the whole lock with no size limit. Network-security rule 1 names "size, count" as well, so a cap
belongs with the `collector-template-name-underscore` format proposal."
