---
id: DEF-001
title: The `debug()` function renders a dump of the whole rendering context into the user's file
status: closed
task: TSK-011
found_by: milestone 2 test (tester), 2026-10-11
severity: minor
release: 0.1
---
## Incident (ISO/IEC/IEEE 29119-3)
- **Scenario violated:** TSK-011 "rendering cannot reach outside its inputs" (unknown function case); the rendering
  wiki page states `debug()` is unknown.
- **Steps:** render an opted-in fragment containing `{{ debug() }}` through `Renderer::render_entry`, with
  `lang = "rust"` and the project name and path set.
- **Expected:** refused with an error naming the fragment, like `lipsum()` and `system('id')`.
- **Actual:** it renders a dump of the engine state — fragment name, the whole context (all variables,
  `project.name`, `project.path`), globals, tests and filters — which would be merged into the project file.
- **Evidence:** `tests/e2e/tests/rendering_hostile.rs`,
  `the_debug_function_is_unknown_as_the_rendering_page_says` (`#[ignore = "DEFECT TSK-011 ..."]`; the fix removes the
  ignore). Engine: minijinja 2.24.0.

## Log
- 2026-10-11: recorded by the Leader from the milestone 2 test (test branch merged 2026-10-11). Fix task: TSK-011
  defect round 1/3.
- 2026-10-11: fixed by TSK-011 defect round 1 (allow-list of engine globals), reviewed, merged; the e2e test runs without `#[ignore]`. Retest at the milestone 3 test.
- 2026-10-12: retested at the milestone 3 test: passed (the test runs without `#[ignore]`). Closed.
