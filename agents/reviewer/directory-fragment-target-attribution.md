# Attributing files to templates: directory fragments (TSK-153 review, 2026-11-18)

- `flatten(...).entries[].target` is the entry's target, which for a directory fragment is the folder, not the
  file. Files below it get `<entry target>/<path inside>` only in `apply::fragments::entry_for_file`
  (`apply-plan.md` step 2). Any code that maps file paths to templates from flattened entries (not from read
  fragments or rendered targets) misses every file of a directory fragment.
- Symptom in TSK-153 round 1: a file of a directory fragment got `templates = []`, and `plan_update` failed with
  `Plan(History(NoTemplate(path)))` even for one template (0.6 planned it fine).
- Probe: an in-memory library with `.with_directory("skill").with_fragment_bytes("skill/SKILL.md", ..)` and an entry
  `fragment = "skill"`; apply at c1, update at c2. Existing update tests have no directory fragment.
- Fixed in round 2 (ff5ca848) by reading each template's fragments with `apply::fragments::read` (`update/writers.rs` `targets_of`); tests in `update/tests/directories.rs`.
