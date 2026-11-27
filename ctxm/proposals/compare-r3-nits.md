# compare-r3-nits
Proposed by: inspector, task `AD-REQ-009-B3-compare-setups` (AD-B4 round 3, on 54af6f1). Merged at library 8b5bf1f.

The inspector's nits, verbatim:

1. **(nit)** `scripts/compare/comparison.jq`, `setups` and `columns` (lines 34-49): `plan_order` orders plans only within one setup.
   - The release plans of one project run under different templates are different setups. This is the amendment 1.2 use, comparing template versions across releases.
   - Their order is the order `group_by(setup_key)` gives. jq compares the fingerprint objects by `roles` and then `templates`, so the order depends on role strings and commit hashes, not on the release.
   - So `setup 1, v0.10` can stand before `setup 2, v0.9`.
   - The order is stable, and the docs are true ("within a setup"). The release-order test covers only one setup. For main.
2. **(nit)** `scripts/compare/comparison.jq`, `item_names` (line 52): `unique` sorts task names as text.
   - So `### Item REQ-900-10A-…` comes before `REQ-900-1A-…`, and the tasks of `v0.10` come before those of `v0.9`.
   - That differs from the columns, which now read numbers as numbers.
   - The docs do not say what order the items come in.
3. **(nit)** `scripts/compare/comparison.jq` line 49: the new `def columns` has the same name as the collector's `def columns` in `format.jq` line 6 (the tasks.csv column names). `program.sh` joins both into one program.
   - jq binds names lexically, so `header`, `csv_line`, `by_column` and `missing_fields` keep the CSV meaning, and nothing breaks today.
   - But it is one word for two concepts in one program (clean-code 10). Any later definition after `comparison.jq`, or a later edit inside it, that means the CSV columns silently gets the comparison's.
   - The old name `plan_columns`, or another unused name, avoids it.
4. **(nit)** Stale text left by the rename:
   - `tests/metrics/compare/comparing.sh` line 94: the `figure_row` comment still names the section `Plan <plan>`. It is now `Plans` (the README's line 42 was updated, this one was not).
   - `tests/metrics/compare/README.md`, Reading order step 5: it still says "setups and plans out". `compared` now gives `{setups, columns, items}`.

Also from the report: "Docs: missing — the B3 item names no pages to read."
