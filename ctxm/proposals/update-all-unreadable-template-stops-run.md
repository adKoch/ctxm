# update-all-unreadable-template-stops-run

Proposed by: standard-worker, task REQ-010-4Kc-e2e-fixtures (report 1).

Proposed: record that `ctxm update --all <template>` fails the whole run (exit 1, before any project) when any template of the library cannot be read, for `docs/cli.md` or a decision. Today a damaged manifest in an unrelated template blocks every project's update. Whether that is intended is the owner's call.
