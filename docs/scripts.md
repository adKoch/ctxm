# Scripts

Every script works from a plain host shell (it re-enters `nix develop`; `install.sh` needs only `nix build`) and
from inside the dev shell.
Logs and scratch files go to `.cache/` (ignored by git): `scripts/check.sh` writes `.cache/check/<step>.log`, the
notices scripts `.cache/notices/`, the browser check `.cache/browser-check/<run>/`, `scripts/test.sh` the report of
the scripts' tests in `.cache/test/` and their scratch copies in `.cache/script-tests/` (removed when they end,
unless `scripts/test.sh` is stopped in the middle of them), `scripts/lint.sh` and `scripts/format.sh` the copies of
the Node stand-ins in `.cache/script-standins/<step>-<random>/`, one folder per run (removed when it ends, unless it
is stopped in the middle), the probe tools `.cache/probe-0.7-project/`, `.cache/probe-terminal-colour/` and
`.cache/released-ctxm/` (Probe tools), `scripts/write-code-point.sh` the new file it renames over its target in
`.cache/write-code-point/` (Writing a code point), and `scripts/release.sh` its default output in
`.cache/release/<tag>/` and temporary work folder in `.cache/release-work/` (`release.md`).

| Script | Does |
|---|---|
| `scripts/build.sh` | the web UI into `web/dist/` (`vite build`, then a check of the page against the server's CSP), then `cargo build` of the workspace |
| `scripts/test.sh` | unit tests and golden vectors (`cargo test`; vectors: `tests/vectors/README.md`), the tests of `scripts/` (`node --test` on the files `scripts/lib/script-tests.sh` names), then the web UI's tests (`vitest run`); before any test it refuses (exit 1) when a named test file is missing, a `*.test.mjs` under `scripts/` is not named there, or `web/dist/` or its `index.html` is missing (the server's tests need the built web UI: run `scripts/build.sh` first), and it fails, naming the files, when a test file holds no test; a focused form runs one crate, one test binary or one test file of `scripts/` alone (Focused test runs) |
| `scripts/lint.sh` | refuses (exit 1), naming them, stand-ins (extension-less, `tests/standins/`) whose first line is neither `#!/usr/bin/env node` nor `#!/usr/bin/env bash`, and folders under `scripts/` it cannot read (as does `scripts/format.sh`); shellcheck on every `scripts/**/*.sh` and the bash stand-ins; `cargo fmt --check` and clippy with warnings as errors; for `web/`: `biome ci` (format and lint), `svelte-check` (type check, warnings fail) and no HTML rendering of text; for the scripts' `.mjs` and the Node stand-ins (each checked as a copy at its own path with `.mjs` added, which the findings name): `biome ci` with `scripts/biome.json` and `tsc` with `scripts/tsconfig.json` (`checkJs`, strict: a parameter without a type, a wrong type, a value that may be `undefined` or `null` where a type without them is declared, and an unknown name or property fail; no DOM types, but for `scripts/browser/lib/in-page/`, whose code runs in the page: `scripts/tsconfig.in-page.json`), both using the packages of `web/` |
| `scripts/format.sh` | `cargo fmt`, `biome check --write` (in `web/`) and `biome check --write` of the scripts' `.mjs` and Node stand-ins (formatting and import order) in place |
| `scripts/check-wiki.sh` | the wiki's limits, front matter and READMEs (`wiki/guidelines.md`) and that every page opens with a one-sentence summary under its title; that no prose line of a page is over 120 characters (front matter, tables, headings and code blocks are not read, and a line that is one code span or one word passes at any length), that every `covers:` entry matches a file, and that every path under `wiki/pages/` named in the code (`scripts/`, `crates/`, `web/src/`, `web/stub/`, `web/tests/`, `web/scripts/`, `tests/`, `nix/`, `flake.nix`) is there; any of these failing fails the check, each named with its page, or its file and line (`wiki/pages/development/wiki-checks.md`) |
| `scripts/check-api.sh` | validates the API contract `docs/api/openapi.yaml` as OpenAPI 3.x with vacuum (rules `docs/api/ruleset.yaml`, offline; warnings fail too) |
| `scripts/notices.sh` | writes `THIRD-PARTY-NOTICES`: `cargo-about` for the crates, then `scripts/notices/render.mjs` for libgit2, zlib, musl, the Rust standard library and the web UI's npm packages; run it after a dependency changes (`packaging.md`) |
| `scripts/check-notices.sh` | fails when `THIRD-PARTY-NOTICES` differs from what `scripts/notices.sh` writes from the locks: a dependency without its notice, a hand edit, or a crate license `scripts/notices/about.toml` does not accept |
| `scripts/check-hidden-characters.sh` | fails when a raw bidirectional or zero-width character (U+202A-U+202E, U+2066-U+2069, U+200B-U+200F, U+FEFF) sits in `scripts/`, `crates/`, `web/src/`, `web/stub/`, `web/tests/`, `web/scripts/`, `tests/`, `nix/`, `flake.nix`, `wiki/`, `docs/`, the archive `agents/` and `records/`, and `web/*.ts`, `web/*.json`, `web/index.html` and the root `Cargo.toml` (every file there, tracked or not, binary ones too, but for the agents' git-ignored scratch folders `agents/<role>/tmp-task/`), naming the file and line; a byte order mark under `tests/vectors/` (the merge cases about it) is allowed |
| `scripts/check-default-shell.sh` | fails when the default dev shell, the released `ctxm` or its source archive would pull Chromium, the audit's tools or the advisory data (`flake.nix`'s `audit` and `browser` shells); each advisory input is replaced by a stand-in while evaluating, with two sets (of other content and another date), so it fetches and builds nothing (short of a fetch by the flake's own code, which happens while evaluating) and sees any use of an input that changes a checked derivation; also fails when a checked closure holds an advisory input at the path `flake.lock` records (a fetch by the flake's own code), when the host's Nix does not date a stand-in from its files (a use of an input's date alone would go unseen), when a named shell's `CTXM_SHELL` is not its name or its `CTXM_FLAKE_HASH` is not what `print_flake_hash` gives, or when `CTXM_SCRIPT`, `CTXM_SETPRIV`, `CTXM_CHROMIUM`, `CTXM_CARGO_AUDIT` or `CTXM_OSV_SCANNER` is not a store path of its program; from a plain shell it first enters the tree's default shell; prints each checked derivation |
| `scripts/check.sh` | the minimal tier: the steps above except `format.sh` and `notices.sh`, one log per step in `.cache/check/`; the summary gives each step's result, time and allowed time (Time budgets) |
| `scripts/browser-check.sh [driver ...]` | the real-browser check, outside the minimal tier: drives the web UI of `ctxm serve` in the flake's Chromium (the `browser` shell), never a browser of the host's; runs its guards' tests first, then the kill check, then the drivers, each on a fresh fixture (The browser check) |
| `scripts/audit.sh` | the dependency audit: fails when `Cargo.lock` or `web/package-lock.json` pins a package with a known vulnerability, naming the package, its version and the advisory; a finding the accepted-advisory list accepts is printed as accepted, with its reason, and does not fail it; offline, against the advisory data `flake.lock` pins, with the tools the audit shell names by path; prints the newest advisory's date of each database; not a step of `check.sh` (`docs/audit.md`) |
| `scripts/update-advisories.sh` | refreshes that advisory data: moves the two advisory inputs of `flake.lock`, and only those, to their newest commits; the only script that fetches advisory data; runs the audit's controls on the new data before it replaces `flake.lock`; prints the newest advisory's date and the number of records before and after (`docs/audit.md`) |
| `scripts/probe-0.7-project.sh` | a probe, outside the minimal tier: compares the e2e tests' project locked by 0.7 (`tests/e2e/src/legacy_sandbox.rs`) with what ctxm 0.7.0, built by the flake from the tag `v0.7.0`, leaves after the same two applies; prints each identical file, or the differences (exit 1) (Probe tools) |
| `scripts/probe-terminal-colour.sh [ctxm arguments]` | a probe, outside the minimal tier: shows what the built `ctxm` prints on a terminal, there with `NO_COLOR=1` and with an empty `NO_COLOR`, and through a pipe, control characters made visible; fails (exit 1) when a run with `NO_COLOR=1` or through a pipe shows colour (Probe tools) |
| `scripts/write-code-point.sh <file> <line> <code point>` | writes one character, given by its code point, at the start of a line of a file of the checkout; refuses (exit 1) a path that is not relative, holds `..` or a control character, or reaches outside the checkout through a link, a code point that is no Unicode scalar value, a line past the end, and a file that is empty, unreadable or read-only; a refusal shows the arguments escaped (Writing a code point) |
| `scripts/install.sh [folder]` | builds the release binary (`nix build .#ctxm`) and puts `ctxm` in the folder (default `~/.local/bin`), replacing an older one; says whether the folder is on the `PATH`; `--help` / `-h` prints the usage (`packaging.md`) |
| `scripts/release.sh <tag> [options]` | prepares a tag's static binary archive (`ctxm-<version>-<arch>-linux.tar.gz` with `LICENSE` and `THIRD-PARTY-NOTICES`), optional LGPL source archive (`--with-source`), `notes.md` from `CHANGELOG.md`, and `SHA256SUMS`; runs `scripts/check.sh` at the tag unless `--skip-checks`; publishes with `--publish` or `--publish-from <DIR>` via `gh` (`release.md`) |

The release binary is built by `nix build`; `scripts/install.sh` calls it and needs only Nix, not the dev shell
(`packaging.md`).
The web steps link `web/node_modules/` to the packages the dev shell built from `web/package-lock.json`; npm never
installs anything (`web-ui.md`).

A script that enters a shell marks the entry with `CTXM_ENTERED_SHELL=<shell>`, and the shell must then say it was
entered: `CTXM_DEVSHELL=1` in the default shell, `CTXM_SHELL=<name>` in the others. One that does not is refused
instead of entered again without end (exit 1):
`error: the audit shell was entered but does not say so; set CTXM_SHELL to its name in nix/named-shells.nix, or unset CTXM_ENTERED_SHELL if it was set outside the scripts`
(for the default shell: `set CTXM_DEVSHELL=1 in nix/default-shell.nix`). The variable is the scripts' own: a value
set by hand gives the same refusal.

A named shell also carries `CTXM_FLAKE_HASH`, the hash of `flake.nix`, `flake.lock` and `nix/*.nix`: a script run in
one built from other files than the ones now (the flake changed after it was entered) enters it again. If the entered
shell still differs, it is refused (exit 1) instead of entered without end:
`error: the audit shell was entered but was built from other flake files than the ones now; git add any new nix/ file, or unset CTXM_ENTERED_SHELL if it was set outside the scripts`
(Nix reads tracked files only, so a new `nix/` file must be added to git first).

## Exit codes
| Code | Means |
|---|---|
| 0 | done |
| 1 | a check found a problem (the tool's own output says what), the script refused its input, or it was stopped over its time budget; a refusal and a stop print an `error: …` line on stderr |
| other | the code of the tool that failed (for example `cargo`'s), passed on unchanged; only 124 comes back as 1, as the budget uses it to mark a stop. A script ended by a signal ends with 128 plus the signal's number (Ctrl-C: 130) |

## Time budgets
Every script except `install.sh` and `release.sh` runs within a time budget, counted from the moment it is inside the
dev shell, or the flake shell it needs (entering a shell, which may download, is not counted). `release.sh` runs `nix
build` and delegates checks to the tag's own `scripts/check.sh`, which enforces its own budget.

| Variable | Sets | Default |
|---|---|---|
| `CTXM_BUDGET_SECONDS` | the budget of the script you start, for this run | 300 |
| `CTXM_STEP_BUDGET_SECONDS` | in `scripts/check.sh`, the budget of each step | the run's budget |

- Set one for a run: `CTXM_BUDGET_SECONDS=600 scripts/check.sh`. A value is a whole number of seconds from 1 to
  99999; any other value is refused before anything runs (exit 1).
- A script over its budget is stopped with every process it started: they are asked to end, and what is left after
  5 seconds is killed. It prints one line on stderr and exits 1. The line says where the budget came from:
  `error: scripts/build.sh stopped: over its budget of 300s (the default; CTXM_BUDGET_SECONDS sets it)`, or
  `(set by CTXM_BUDGET_SECONDS)` when the variable is set.
- A script called by another script runs inside the caller's budget. `scripts/check.sh` refuses to run inside
  another script's budget (exit 1).
- Ctrl-C or Ctrl-\, or a TERM, HUP or QUIT signal to the script, stops every process it started in the same way;
  the script then ends by that signal. Ctrl-Z suspends the script with every process it started, and `fg` or `bg`
  continues them; the budget's time goes on while they are suspended. A stop or a Ctrl-Z that comes just as the
  processes start is not lost, but for a window of two commands where a stop is left to the watch below
  (`wiki/pages/development/script-budgets/limits.md`).
- If the script's shell is killed without a chance to stop them (KILL, or a kill of its process group, as a command
  runner may do), the processes it started are stopped the same way: the stop starts within a second, and what is
  left 5 to 6 seconds later is killed. This holds too when the shell is killed in the middle of a stop or while
  suspended, and when it ends by a failure of its own in the middle of a run. A TERM sent to a script's processes by
  anything else (one of them signalling its own group) stops nothing more while the script's shell lives, and does
  not put that kill off once the shell is gone, however often it comes.
- If the budget's clock ends early by itself (it was killed), the script is stopped the same way and fails (exit 1)
  with one line on stderr, also for a step of `scripts/check.sh` (whose step is then `FAILED`):
  `error: scripts/build.sh: the clock of the time budget ended early (status <n>); the run was stopped, run it again`.
  A wait for the run that ends with neither the run nor the clock (it should not happen) is answered the same way:
  `error: scripts/build.sh: the wait for the run ended with no answer (status <n>); the run was stopped, run it again`.
- A script that needs one of the flake's other shells (`audit`, `browser`) enters it before its budget starts, and
  refuses to be called from inside another script's budget (exit 1): entering may download.
- `scripts/probe-0.7-project.sh` builds ctxm 0.7.0 before its budget starts, for the same reason, unless it is called
  inside another script's budget: then the build runs inside that budget (Probe tools).
- A script within a budget gets no input: its standard input is empty, and a read from the terminal fails instead of
  waiting.
- The processes a script starts are not the terminal's foreground job, but still write to it and change its settings
  without being stopped. Under `stty tostop` (off by default), the Node tools of `build.sh`, `lint.sh` and `test.sh`
  are stopped by the terminal: Node gives back the signals the budget ignores for them.
- The budget's own tools (`timeout`, `tail`, `env`, `sleep`) are the dev shell's coreutils, never the host's.
  `scripts/install.sh` has no budget: it runs outside the dev shell, and its time is `nix build`'s.

### In `scripts/check.sh`
The summary has one line per step: its name, its result, the time it took and the time it was allowed. The name
column is as wide as the longest name. A run with `CTXM_STEP_BUDGET_SECONDS=20`:

```
build                   ok       16s of 20s
lint                    FAILED   8s of 20s (.cache/check/lint.log)
test                    STOPPED  20s of 20s (.cache/check/test.log)
check-wiki              ok       3s of 20s
check-api               ok       0s of 20s
check-notices           ok       4s of 20s
check-hidden-characters ok       0s of 20s
check-default-shell     ok       9s of 20s
total                            60s of 300s
```

- A step is allowed its own budget or what is left of the run's, whichever is less.
- A step over its own budget is `STOPPED` and counts as a failed step; the next steps still run. Stderr gets
  `error: step test stopped: over its budget of 20s (set by CTXM_STEP_BUDGET_SECONDS)`.
- The step that uses up the run's budget is `STOPPED` and ends the run; the steps after it do not run. Stderr gets
  `error: scripts/check.sh stopped: over its budget of 300s (the default; CTXM_BUDGET_SECONDS sets it)`.
- A stopped step's time includes ending what it had started; its log holds what it printed until the stop.
- With a failed or stopped step the run exits 1, ending with `error: <n> step(s) failed`.

## Focused test runs
`scripts/test.sh` runs every test. A form's word as its first argument runs only what the form names, within the same
time budget; nothing else is started.

| Run | Does |
|---|---|
| `scripts/test.sh` | every test: the Rust workspace, the tests of `scripts/`, the web UI's |
| `scripts/test.sh <cargo test args>` | every test, with the arguments given to `cargo test` alone: `scripts/test.sh -- --nocapture` prints what the Rust tests print; a word runs only the Rust tests of that name, and still every other test |
| `scripts/test.sh --crate <crate> [cargo test args]` | only the Rust tests of that crate (`cargo test --package <crate>`), by the name in its `Cargo.toml`: `scripts/test.sh --crate ctxm-core`; a word after it runs only the crate's tests of that name |
| `scripts/test.sh --crate <crate> --test <binary>` | only that test binary of the crate, by cargo's own `--test` and the name of the file or folder in the crate's `tests/`: `scripts/test.sh --crate ctxm-e2e --test cli_status`; `--lib` in its place runs only the crate's unit tests |
| `scripts/test.sh --script <file>` | only that test file of `scripts/` (`node --test`), by its name in `scripts/lib/script-tests.sh`, written from the repository's root: `scripts/test.sh --script scripts/lib/tests/shell-entry.test.mjs`; it fails, as the full run does, when the file holds no test |

- A crate or test binary cargo does not know is refused by cargo, with its own `error:` line and code (101).
- `--crate` without a name is refused (exit 1):
  `error: --crate needs a crate's name; run scripts/test.sh --crate <crate> [cargo test args]; no test was run`.
- The crate form asks for the built web UI as the full run does, whatever the crate: without `web/dist/` it refuses
  and says to run `scripts/build.sh` first.
- `--script` runs only a file `scripts/lib/script-tests.sh` names, given as that list writes it. Any other name is
  refused (exit 1), also when the file exists; a name that is not a plain word is printed quoted:
  `error: test file not named in scripts/lib/script-tests.sh: <name>; give it as that list writes it (from the repository's root), or name it there; no test was run`.
  A new test file is named in the list first. A named file that is missing is refused as in the full run
  (`error: test files missing: …`).
- `--script` without a file, or with more than one, is refused (exit 1):
  `error: --script takes one test file; run scripts/test.sh --script <file>; no test was run`.
- Adding a form: `wiki/pages/development/scripts/focused-tests.md`.

## Probe tools
A probe tool answers one question on the tree as it is, where no saved test can. It is no step of
`scripts/check.sh`, and it says what it found: exit 0, or 1 with an `error:` line.

- Each needs `scripts/build.sh` to have run, and writes only under `.cache/`: a folder of the run's own,
  `.cache/<the script's name>/run.<random>/`, removed when the script ends unless its last line names it. A run
  stopped in the middle (its budget, Ctrl-C) leaves its folder, and a kept one stays: delete them. Outside the
  checkout only Nix writes, as for every script: its store and its own caches (`~/.cache/nix`).
- A `ctxm` a probe starts gets an empty home inside that folder and none of the caller's variables, so it reads no
  config, registry or library of yours.
- Adding one: `wiki/pages/development/scripts/probe-tools.md`.

### `scripts/probe-0.7-project.sh`
The e2e tests keep a project as ctxm 0.7 left it, as text: `legacy_sandbox::locked_by_0_7()`
(`tests/e2e/src/legacy_sandbox.rs`) holds 0.7's lock and registry and builds the managed files. No test holds that
text to 0.7. This probe does: run it before and after changing the fixture.

- ctxm 0.7.0 is built by the flake from the tag `v0.7.0` of this repository (`nix build` of that revision, with the
  locks the tag holds). No `ctxm` or `git` of the host's is called.
- The first build takes about a minute and downloads what the tag's locks pin and the Nix store lacks: the release
  toolchain and 0.7.0's crates, about 155 MiB when the store holds only the dev shell. It happens before the time
  budget starts. The build is linked as `.cache/released-ctxm/0.7.0`, so a garbage collection of the store keeps the
  binary. The link does not keep the tag's locked inputs, which Nix reads to evaluate the tag: after a garbage
  collection a run may download those again.
- The fixture is put on disk by a small crate, `scripts/probe-0.7-project/`. Each run copies it into its folder with
  the workspace's `Cargo.lock` and builds it with `cargo build --offline` into `.cache/probe-0.7-project/target/`,
  which two runs at once share (cargo locks it): no crate is fetched and no lock is written in the tree. About 25 s
  the first time, about 550 MB.
- The fixture's program and 0.7.0 run with none of the caller's variables, each with a home of the run's; libgit2
  still reads the machine's git config (`/etc/gitconfig`), as in every e2e test.
- The fixture's home is set aside, and where it stood 0.7.0 runs `apply coding` and `apply nix` on a project holding
  the user's `coding.md`, with the fixture's library. The registry names the project's path, so it is compared as it
  is. Then every file of the two homes is compared byte for byte, and every file and folder by its type and
  permissions.

Identical (exit 0, about 2 s):

```
identical: .local/share/ctxm/registry.toml
identical: project/.ctxm/base/coding.md
identical: project/.ctxm/ctxm.lock
identical: project/.ctxm/rendered/coding.md
identical: project/.ctxm/rendered/nix.md
identical: project/coding.md
identical: project/nix.md
legacy_sandbox::locked_by_0_7() is what ctxm 0.7.0 leaves: every file above is the same, byte for byte, and every file and folder has the same mode
```

- A difference (exit 1) prints `diff`'s lines, the fixture's side first: the contents, then the lists of modes
  (`<type and permissions> <path>`, as `ls -l` writes them). Then
  `error: legacy_sandbox::locked_by_0_7() is not what ctxm 0.7.0 leaves (above, the fixture's side first); both homes are kept in .cache/probe-0.7-project/run.<random>/`.
- Refused (exit 1), with nothing compared:
  `error: ctxm 0.7.0 cannot be built from the tag v0.7.0 of this repository (nix says why, above); fetch the tag if the checkout lacks it`,
  `error: the tag v0.7.0 builds "<what it says>", not ctxm 0.7.0; the tag was moved`, and
  `error: ctxm 0.7.0 did not apply <template> (.cache/probe-0.7-project/run.<random>/apply-<template>.log); nothing was compared`.
- The user's `coding.md` is the fixture's own (`OWN_CODING_MD`): it is what 0.7.0 is given, not what it wrote, so a
  change to it alone still compares as identical.

### `scripts/probe-terminal-colour.sh [ctxm arguments]`
The tests read `ctxm` through a pipe, where it never paints. This probe runs the built `ctxm` four times and prints
what each run showed, control characters made visible as `cat -v` writes them (ESC is `^[`, a byte above 127 `M-…`):

| Run | Colour |
|---|---|
| on a terminal | what the command paints |
| on a terminal with `NO_COLOR=1` | none may show |
| on a terminal with an empty `NO_COLOR` | as on a terminal: an empty `NO_COLOR` switches nothing off |
| through a pipe | none may show |

Without arguments it runs `ctxm status`, refused in a folder ctxm does not manage:

```
== on a terminal: exit 1, 2 colour sequence(s)
^[[31merror:^[[0m "<home>" is not managed by ctxm: it has no .ctxm/ctxm.lock
== on a terminal with NO_COLOR=1: exit 1, 0 colour sequence(s)
error: "<home>" is not managed by ctxm: it has no .ctxm/ctxm.lock
== on a terminal with an empty NO_COLOR (colour stays on): exit 1, 2 colour sequence(s)
^[[31merror:^[[0m "<home>" is not managed by ctxm: it has no .ctxm/ctxm.lock
== through a pipe: exit 1, 0 colour sequence(s)
error: "<home>" is not managed by ctxm: it has no .ctxm/ctxm.lock
```

- Each heading gives the exit code of `ctxm` and the number of colour sequences (`ESC [ … m`) the run showed. On a
  terminal both streams are the terminal; through a pipe both are one pipe.
- The probe exits 0 when the two runs that may show no colour show none, whatever `ctxm` answered. Otherwise 1:
  `error: colour where none may show: on a terminal with NO_COLOR=1; through a pipe` (the runs that did). A command
  that paints nothing shows 0 everywhere, which says nothing about colour: pick one that paints.
- Without arguments the terminal run must paint: if it shows no colour, `script` gave no terminal and nothing is
  judged (exit 1):
  `error: ctxm status showed no colour on a terminal: script gave it none, or its error is no longer painted; nothing was judged`.
- The terminal is util-linux's `script`, the dev shell's, by its path in `CTXM_SCRIPT` (`setup.md`); another path is
  refused (exit 1). `script` is started with no variable but the dev shell's bash as its shell, and every run starts
  the same command, word by word: an argument with a space, a quote, `;`, `$(…)` or `>` reaches `ctxm` as it was
  given, on the terminal as through the pipe. No input reaches `ctxm`: a command that asks shows its review, then
  ends as aborted (exit 3).
- `script` starts `ctxm` in a session of its own, outside the run's process group: a stop of the probe reaches
  `ctxm` through `script` (`wiki/pages/development/script-budgets/extending.md`).
- Each run's home is empty: a command that needs a library or a project shows its refusal.
- `CTXM_BINARY=<path>` probes that `ctxm` instead of `target/debug/ctxm`; a relative path is read from the
  repository's root, as the browser check reads it, and a build in another `CARGO_TARGET_DIR` is named this way. A
  missing one is refused (exit 1).

## Writing a code point
A tool input turns a `\uXXXX` an agent writes into the character before any script reads it, so a text that must hold
a character it may not show raw (a bidirectional control, a zero-width space; `scripts/check-hidden-characters.sh`
refuses them raw) gets it from this script, by plain hex digits.

`scripts/write-code-point.sh <file> <line> <code point>` puts the character before the first character of the line.

- `<file>` is a path from the repository's root to a file that exists there. A `..`, an absolute path, an empty one,
  one holding a control character (the shell drops a trailing newline from a found path) and a folder are refused,
  and so is a link that leaves the checkout (the file written is the one the path finally names, which must lie
  inside it). A file that cannot be read, a read-only one and an empty one (it has no line) are refused too.
- `<line>` is a whole number from 1 to the file's number of lines (a last line without its newline counts).
- `<code point>` is 1 to 6 hex digits, with or without `U+`: a Unicode scalar value, so not U+D800 to U+DFFF and not
  above U+10FFFF.
- Nothing on the command line is read as shell text: a path holding a space, a quote, a `*` or `$(...)` is only a path.
  An argument a refusal shows is escaped, every byte outside printable ASCII (`$'1\n'`), so a newline, an escape
  sequence or a bidirectional control in it never reaches the terminal raw.
- The file is made anew under `.cache/write-code-point/` and renamed over the target, so a refusal or a stop leaves
  the target as it was, and a stop leaves at most a file in that ignored folder. Its mode stays; being a new file, it
  keeps no hard link, ACL or extended attribute of the old one. Nothing else is written.
- Exit 0 with no output, or 1 with one `error:` line, for example
  `error: line 4 is past the end: the file has 3; give a line from 1 to 3`,
  `error: U+D800 is no Unicode scalar value (a surrogate, or above U+10FFFF); give another` or
  `error: docs/../x holds a '..'; give the path from the repository's root`.
- Its saved test is `scripts/lib/tests/write-code-point.test.mjs`.

## The browser check
`scripts/browser-check.sh` needs a built `ctxm` (`scripts/build.sh`) and nothing of the host's: it enters the
flake's `browser` shell (a first entry downloads Chromium, about 1.9 GB) and starts that browser, headless. It
drives the browser over a debugging pipe, so the browser opens no port; each browser and each `ctxm serve` is
started by the shell's `setpriv` (`$CTXM_SETPRIV`, by its path), so they end with the check.

| Run | Does |
|---|---|
| `scripts/browser-check.sh` | the kill check, then every driver of the default run, all at once (about 50 s) |
| `scripts/browser-check.sh <driver> ...` | the kill check, then only the named drivers; an unknown name is refused and lists the names |
| `CTXM_BINARY=<path> scripts/browser-check.sh` | checks that `ctxm` (a release build, `result/bin/ctxm`) instead of `target/debug/ctxm` |

| Driver | Drives |
|---|---|
| `merge-conflicts` | the library and the projects, then resolves three conflicts in the merge view: typed (a CRLF file), by the revert arrows, and after a review that went stale; the page's CSP with a control violation |
| `hostile-names` | preview and Compose (by link, by copy, with refused names), then a project whose folder, file and content hold RLO, ZWSP and NBSP: none may show raw |
| `template-versions` | a template's released versions: the version selector, used from the keyboard, opens each release at its own address and keeps the focus; a reload, back and forward come to the same version; *Show the latest* on a released version puts the focus on the new selector; after *Stay* on the leave question the selector shows the version the page still shows; the hostile template's NBSP shows escaped on every version |
| `clash-warning` | projects whose templates link two versions of `coding`: their incoming changes and their draft show the clash warning in words, with the release that removes the clash or that none does; a library that lost a release says the clashes were not read, never that nothing clashes; the hostile folder name shows escaped |
| `addresses` | every kind of screen by its address: a reload, then back and forward over all of them, keep the address and what the screen shows; the token is in no address, history entry (each read as the walk comes to it), title or text |
| `look` | every kind of screen in the light and the dark scheme, at 1280 px and as a 360 px phone: each text meets its contrast limit (4.5:1, 3:1 when large), and at 360 px neither the page nor the screen scrolls sideways; screenshots of each |
| `keyboard` | every kind of screen from the keyboard: each Tab stop shows its focus and Tab comes round to the first (a trap, or more than 40 stops, fails), Tab reaches the sidebar, Enter follows a link |
| `merge-insertion` | not in the default run: with `INSERT` (`text`, `paste` or `native`) and `REPEAT=<n>` (1 to 100) it repeats a three-line insertion into the merge view and reads it back; another value is refused |

The drivers `addresses`, `look` and `keyboard` visit the same screens, the hostile project's among them; `look` and
`keyboard` first check that their check sees a planted break (a faint text, a wide box, a button without a focus
ring). The kill check runs first in every run, alone: a browser started as a driver's is held by a process of its own,
which is KILLed; no process of the browser may be left a second later (`kill-check` in the summary, counted as a
driver when it fails).

- Each run writes a folder `.cache/browser-check/run-<id>/`: `<driver>.log` (the text of every screen, `PASS` and
  `FAIL` lines), `<driver>/shots/` (screenshots; `failed.png` after an error) and `<driver>/root/` (the fixture's
  home, library and projects). Two runs at once share nothing. Delete the folders when they are not needed.
- The summary names the browser and gives one line per driver: `ok` or `FAILED`, its time and its log. A driver
  fails by a `FAIL` line or by an error (a `FAILED` line: a control that never came, a server that did not start).
- Exit 0 when every driver passed and all it started was stopped; 1 when one failed (`error: <n> driver(s)
  failed`), a stop could not finish after a retry (`error: could not stop …` with the PIDs to stop, then a closing
  line), or the check refused (`error: …`: no `ctxm`, an unknown driver, a browser or a `setpriv` that is not the
  flake's, a browser that holds a listening socket outside its temporary folder, at its start or when its driver
  ends, or whose sockets could not be seen, a guard test that fails, is missing, is not named in
  `scripts/lib/script-tests.sh` or holds no test). Text from outside in these lines is escaped (`\u{…}`).
- Everything the browser writes is thrown away at the end: its profile and home inside the run's folder, a
  temporary folder in `/tmp`. A stop (the budget, Ctrl-C, TERM) stops the servers and browsers it started, by PID.
- When the check's own process is killed (KILL), its servers and browsers end within a second and no listener of
  theirs is left; the run's folder and the browsers' `/tmp/ctxm-browser-*` folders stay: delete them. A KILL in the
  first millisecond of a server's start can leave that `ctxm serve`: stop it by its PID
  (`wiki/pages/web-ui/checks/browser-drivers/pipe-and-children.md`).
- Adding a driver, and what must not change: `wiki/pages/web-ui/checks/browser-drivers/`.
