# Wiki checks: the inspector's round-1 nits (not blocking)
Proposed by: inspector, task `REQ-012-7P-wiki-checks` (inspection 1, `ctxm/tmp/REQ-012-7P-wiki-checks/inspection-1.md`, findings 1-12, verbatim there).

Left open when 7P merged; nothing blocking. Short labels:
1. `CODE_PLACES` does not read the root `Cargo.toml` (names a wiki page today) nor the `web/*` files the hidden-character check reads; guidelines list `web/` whole.
2. `wiki-copy.mjs` builds the scratch wiki from a third, narrower path pattern; the tests' outcome depends on every file under `scripts/` and `nix/`.
3. Data files (vectors, fixtures) under `tests/` and `crates/` that must name a made-up `wiki/pages/…` path have no way out.
4. A missing code place gives grep's raw line plus an `error:` naming an internal function; the saved test pins GNU grep's wording.
5. The nine code places are written in four files.
6. The glob/placeholder character set is held twice in two notations.
7. Outside text escaped in one finder, raw in two; `%q` in the host's locale.
8. A `covers:` entry like `web/**/*.ts` walks the whole tree first.
9. A quoted `covers:` entry gets a misleading finding; a double-backtick span is read as prose.
10. `wiki-findings.sh` as the pattern: where the next finder goes, three verbs, sorting wording, two styles in `check-wiki.sh`.
11. `reviewed:` dates not moved on changed pages; the guidelines do not say whether they should.
12. The `budget-group.sh` comment: two wordings, and an earlier look's subshell not covered by the argument.
