---
covers: [crates/core/src/library/tests/two_versions.rs, crates/core/src/library/tests/two_versions_support.rs, crates/core/src/library/tests/clash_warning.rs, crates/core/src/library/tests/clash_remedy.rs, crates/core/src/library/tests/clash_lines.rs, crates/core/src/library/tests/clash_groups.rs, crates/core/src/library/tests/flatten_at.rs, crates/core/src/history/tests/plan_clash_support.rs]
reviewed: 2026-11-28
---
# Testing two versions side by side

The test library for layers and the clash warning, and what each test file holds (`README.md`).

`two_versions_support.rs`: `TwoVersions::new()` is a library where `coding` was released at 2.0 and 3.0 (both write `RULE.md`; 2.0 `OLD.md`; 3.0 `NEW.md` and a plain link to `extra`), `python` links `coding@2.0` and `godot` `coding@3.0`, `python` was released at 1.0, 1.1 (linking `coding@3.0`) and 1.2. `with_template`, `with_release_of`, `library()`, `release`, `pin` (what a clash names), `coding_at` (an entry's `read_from`); `linking(&[...])` and `names(&[...])`.
- `two_versions.rs`: layers, the winner, a commit pin, one commit, the lineage.
- `clash_warning.rs`: the clash, the remedy, no remedy, an override, the line.
- `clash_remedy.rs`: two linkers, another link, a linker linked from a release, every changeable place, one lookup per pair, a template the caller lists now never replaced by a release (`a_template_the_caller_lists_now_is_never_replaced_by_a_release`: callers of `clashes` behave as before).
- `clash_lines.rs`: commit pins, `line_at_commit`, escaping.
- `clash_groups.rs`: clashes grouped per pair of pins.
- `history/tests/plan_clash_support.rs`: the plans' clash scenarios (`TwoVersions` with `godot` released linking
  `coding@3.0`, projects pinned as a scenario needs, `read_groups`), used by the plan tests
  (`../../../../history/plans/update/clashes.md`).
- `flatten_at.rs`: a version, none, a missing one.

