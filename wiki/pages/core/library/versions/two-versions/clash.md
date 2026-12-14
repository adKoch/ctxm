---
covers: [crates/core/src/library/clash.rs, crates/core/src/library/clash/**]
reviewed: 2026-11-29
---
# The clash warning

What `clashes` returns when two layers of one template write the same entry, and the remedy it names (`README.md`).

## The warning
`clashes(library, &templates)` (`clash.rs`) flattens as `flatten_list` does and returns the `Clash`es; the flattening
is unchanged: for each entry used that another layer of its template writes too, `template`, `fragment`, `target`,
`used` (the later pin), `replaced`, `removed_by`. An entry a linking template overrides is no clash. `Display` gives
one escaped line: ``` `coding@2.0` and `coding@3.0` both write `coding/rule.md` to `RULE.md`; `coding@3.0`, linked
later, is used; `python@1.1` links `coding@3.0` only and would remove the clash ```. A commit pin reads
``` `extra` at commit `<id>` ```, `Now` ``` `coding` without a version ```. A plan and the status read a `Now` layer as its commit first (A1.4), so their clashes never name `Now`. `clashes_listed(library, &listed)` returns the same for templates each read from its `Listed.from`, as
a project pinned them. `ClashGroup`s (`clash/groups.rs`) group them per pair of pins.

A plan finds its clashes with `clashes_of_plan` (`clash/plan.rs`): it reads a layer held
as the opened commit as that commit before finding them, so the warning names a commit, and gives the plan its
`PlanClashes` (`../../../history/plans/update/clashes.md`). Both `clashes_of_plan` and `project_versions` walk each
instance independently through `clashes_of_instances` (`clash/instances.rs`), rendering format-2 target paths with
each instance's presets and values so two instances at different pins only warn on rendered targets that actually
collide.

## The remedy
`removed_by` (`clash/remedy.rs`) is a `Remedy { release, links }`: the latest newer release of the older version's linker that removes the clash. Its `template.toml` links the template only at the newer version, and the whole request, flattened again with it in the linker's place wherever the project can change the link (a listed template or one read now), reads no layer of the older version. A linker linked inside a release cannot move: no remedy. An update of every template never names one: each listed template is already at its latest release. Two versions only. A release that does not read or flatten is skipped; a store failure is an error.
