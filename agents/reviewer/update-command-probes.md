# Probing `ctxm update` by hand (TSK-035 review, 2026-10-12)

- A library by hand in a few seconds: `CTXM_LIBRARY=<tmp>/lib ctxm library init`, write
  `lib/local/templates/<t>/template.toml` and `lib/local/fragments/<t>/...`, `git -C lib add -A && git -C lib commit`
  (set `GIT_AUTHOR_*`/`GIT_COMMITTER_*` and a temporary `HOME`). `echo y | ctxm -C proj apply <t>`, change the
  library, commit again, then `ctxm -C proj update --dry-run`.
- A pre-existing user file the template later drops shows `drop ... restored to how it was before ctxm`; the
  `diff --incoming` of it goes from the merged file back to the user's original.
- "Changed while the question waited": `( sleep 0.7; echo x >> proj/a.md; echo y ) | ctxm -C proj update` must exit 1
  with nothing written; the worker's e2e suite does not cover it.
- After a conflicting update, a second `update` is "up to date" and exits 2; in `--porcelain` it prints only the
  `up-to-date` record (no `conflict` records), so scripts must ask `status` which files are conflicted.
