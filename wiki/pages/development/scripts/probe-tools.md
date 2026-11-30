---
covers: [scripts/probe-0.7-project.sh, scripts/probe-0.7-project/**, scripts/probe-terminal-colour.sh, scripts/lib/probe-runs.sh, scripts/lib/released-ctxm.sh, docs/scripts.md]
reviewed: 2026-11-30
---
# Probe tools

The probe scripts `scripts/probe-*.sh`: what one is, how the two are built and how the next is added; what each prints
and refuses is in `docs/scripts.md` (Probe tools).

- A probe tool is a probe kept as a script, because its question comes back and no saved test can hold it: no test
  builds ctxm 0.7.0, and every test reads `ctxm` through a pipe. It reports on the tree as it is, and has no saved
  test of its own (`../../testing/helper-tools/probes.md`).
- When to run each: `when-to-run.md`.

## Reading the code
1. `scripts/lib/probe-runs.sh`: the run's folder (`make_run_folder`) and when it stays (`KEEP_RUN_DIR`).
2. `scripts/probe-terminal-colour.sh`: the header, `main`, `show_run`, `write_command`, then the two ways to start
   it: `on_terminal`, `through_pipe`.
3. `scripts/probe-0.7-project.sh`: the entry lines (the build before the budget), `main`, then each step in call order.
4. `scripts/lib/released-ctxm.sh`: the build, `released_ctxm`, and why a script builds twice.
5. `scripts/probe-0.7-project/main.rs`: the crate that puts an e2e fixture on disk.

## Adding a probe tool
The colour probe came second and is the example to copy.
1. Name it `scripts/probe-<what it looks at>.sh`. Start with the entry lines (`../script-budgets/extending.md`), then
   source `lib/probe-runs.sh`.
2. Write `main` first: the refusals (`require_...`), `remove_run_folder_at_exit`, `make_run_folder`, the steps, the
   report. Everything the probe writes goes into `RUN_DIR`.
3. Start every program with `env --ignore-environment`; a `ctxm` inside an empty home of the run, with only `HOME`
   and the variables the question needs. A command another program starts (`script`) is written word by word to a
   file of the run, never handed over as text.
4. Report the facts on stdout, then a verdict. Exit 1, through `die`, for what holds whatever the input (a painted
   pipe, a difference) and for a control that failed (an unpainted terminal). Set
   `KEEP_RUN_DIR` when a line names a file of the run.
5. A tool of the flake is started by its path (`CTXM_SCRIPT`), checked with `store_path_pattern` (from
   `lib/default-shell-closures.sh`), the pattern taken apart from the match. A released `ctxm` comes from
   `lib/released-ctxm.sh` (`../script-budgets/extending.md`): `0.7.0` builds the tag `v0.7.0`.
6. An e2e fixture on disk comes from a crate like `scripts/probe-0.7-project/`: outside the workspace, depending on
   `ctxm-e2e` by path, copied into the run and built `--offline` into a shared target folder. It forgets the fixture
   (`mem::forget`), so its folders stay, and prints where they are. No check compiles it.
7. Add the rows (`README.md`, Adding a script) and the section in `docs/scripts.md` (Probe tools).
8. Probe the probe: a control that must fail, each refusal, shell characters in an argument, a run from a plain
   shell and one inside `nix develop`, and `git status` unchanged after.

## What must not change
- A probe tool writes only under `.cache/`, and Nix its store and caches. It never reads or writes the caller's home,
  config, registry or library, and calls no `ctxm` or `git` of the host's.
- It needs no new flake input or tool and fetches nothing itself: `cargo` runs `--offline`. Only Nix downloads, what
  a tag's locks pin, before the budget.
- It is no step of `check.sh` and is named in no list of tests. A question a test can hold becomes a test
  (`../../testing/helper-tools/probes.md`, From probe to test).
- `probe-0.7-project.sh` rewrites no path before it compares: 0.7.0 runs where the fixture's home stood.
- The fixture crate is never built inside `scripts/`: the tree gets no second `Cargo.lock` and no `target/`.
- The colour probe judges only the runs where no colour may show; what a terminal shows depends on the command.
