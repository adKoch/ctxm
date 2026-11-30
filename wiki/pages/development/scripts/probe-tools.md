---
covers: [scripts/probe-0.7-project.sh, scripts/probe-0.7-project/**, scripts/probe-terminal-colour.sh, scripts/lib/probe-runs.sh, scripts/lib/released-ctxm.sh, docs/scripts.md]
reviewed: 2026-11-30
---
# Probe tools

The probe scripts `scripts/probe-*.sh`: what one is, how the two are built and how the next is added; what each prints
and refuses is in `docs/scripts.md` (Probe tools).

- A probe tool is a probe kept as a script, because its question comes back and no saved test can hold it: no test
  builds ctxm 0.7.0, and every test reads `ctxm` through a pipe. It reports on the tree as it is, and has no saved
  test of its own (`../../testing/helper-tools.md`).
- When to run each: `when-to-run.md`.

## Reading the code
1. `scripts/lib/probe-runs.sh`: the run's folder (`make_run_folder`) and when it stays (`KEEP_RUN_DIR`).
2. `scripts/probe-terminal-colour.sh`: the header, `main` (its four runs read as a list), `show_run`, then the two ways
   to start `ctxm`: `on_terminal`, `through_pipe`.
3. `scripts/probe-0.7-project.sh`: the entry lines (the build before the budget), `main`, then each step in call order.
4. `scripts/lib/released-ctxm.sh`: `build_released_ctxm`, and why a script calls it twice.
5. `scripts/probe-0.7-project/main.rs`: the crate that puts an e2e fixture on disk; its `Cargo.toml` says where it is
   built.

## Adding a probe tool
The colour probe came second and is the example to copy.
1. Name it `scripts/probe-<what it looks at>.sh`. Start with the entry lines (`../script-budgets/extending.md`), then
   source `lib/probe-runs.sh`.
2. Write `main` first: the refusals (`require_...`), `remove_run_folder_at_exit`, `make_run_folder`, the steps, the
   report. Everything the probe writes goes into `RUN_DIR`.
3. Start a `ctxm` from inside a home of the run, with `env --ignore-environment HOME=<that home>` and only the
   variables the question needs. A state the caller names (`CTXM_PROBE_HOME`) is copied, never used in place.
4. Report the facts on stdout, then a verdict. Exit 1, through `die`, only for what holds whatever the input (a
   painted pipe, a difference). Set `KEEP_RUN_DIR` when a line names a file of the run.
5. A tool of the flake is started by its path (`CTXM_SCRIPT`), checked with `store_path_pattern`. A `ctxm` of another
   release comes from `build_released_ctxm_before_budget <version>` between `ensure_devshell` and `ensure_budget`,
   and `build_released_ctxm <version>` inside the budget: `0.7.0` builds the tag `v0.7.0`.
6. An e2e fixture on disk comes from a crate like `scripts/probe-0.7-project/`: outside the workspace, depending on
   `ctxm-e2e` by path, built `--offline` as a copy in the cache. It forgets the fixture (`mem::forget`) so the
   temporary folders stay, and prints where they are. No check compiles it.
7. Add the rows (`README.md`, Adding a script) and the section in `docs/scripts.md` (Probe tools).
8. Probe the probe: a control that must fail (a changed fixture text, a `ctxm` that always paints), each refusal, a
   run from a plain shell and one inside `nix develop`, and `git status` unchanged after.

## What must not change
- A probe tool writes only under `.cache/`. It never reads or writes the caller's home, config, registry or library,
  and calls no `ctxm` or `git` of the host's.
- It needs no new flake input or tool and fetches nothing itself: `cargo` runs `--offline`. Only Nix downloads, what
  a tag's locks pin, before the budget.
- It is no step of `check.sh` and is named in no list of tests. A question a test can hold becomes a test
  (`../../testing/helper-tools.md`, From probe to test).
- `probe-0.7-project.sh` rewrites no path before it compares: 0.7.0 runs where the fixture's home stood.
- The fixture crate is never built inside `scripts/`: the tree gets no second `Cargo.lock` and no `target/`.
- The colour probe judges only the runs where no colour may show; what a terminal shows depends on the command.
