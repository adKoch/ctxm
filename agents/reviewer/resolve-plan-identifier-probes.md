# Resolve-with-content plan: probes (TSK-046 review)

- Mutation probe script that worked: `agents/reviewer/tmp-task/probe.sh` pattern — one `git archive` copy, per case
  `cp file file.orig; sed -i; cmp` (equal = "not applied"), `touch`, `cargo test -q --offline -p ctxm-core`, restore
  and `touch` again; one shared `CARGO_TARGET_DIR`. 15 core cases took about 4 minutes in `nix develop`.
- `resolve/identity.rs`: dropping any single one of path, lock before, content or write plan survives by
  construction (the write plan is derived from the others, and the lock after / file write cover them); only the
  file-on-disk input is caught alone (an edited disk file with the same content gives the same write plan). Not a
  missing test.
- `apply` marks risks on every planned file (`apply/plan.rs`, `risks_of` for each target) and counts only created or
  modified ones; compare a new review's `risks` with that, not only with `code_running_changes`.
