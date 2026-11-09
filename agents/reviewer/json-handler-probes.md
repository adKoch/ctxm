# JSON handler probes (TSK-105 review, 2026-11-09)

A probe crate (wiki/pages/development/working-in-worktrees.md) over `JsonHandler::combine`, each case under
json-merge and json-override, ran in about a minute. Shapes worth keeping for TSK-106/107 reviews:
- override of the last member plus an added key (replace and insertion meet at one offset);
- object vs scalar vs array clashes, root of another kind (override replaces the whole file);
- empty `{}`/`[]` nested in a spread file and as the root; one-line file with a spread fragment;
- closing bracket on the last entry's line; first entry on the `{` line; tabs; trailing spaces after the last entry;
- CRLF file with a multi-line override; mixed endings (new lines take the first break);
- BOM-only fragment, BOM + whitespace-only file; duplicate keys via escapes (`"a"`, `"a"`);
- nesting 128 (valid) and 129 (invalid); huge exponents (`1e99999999999999999999` saturates: equal to `...98`);
- bad existing / bad fragment x [None, replace, skip-if-exists, append].
Result in TSK-105: no data loss or panic; only the exponent saturation and lone-surrogate keys as odd corners.
