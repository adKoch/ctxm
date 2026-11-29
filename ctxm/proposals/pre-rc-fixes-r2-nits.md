# pre-rc-fixes-r2-nits

Proposed by: inspector, task v0.8-pre-rc-fixes (inspection r2). Six nits, three Docs lines, four proposals; quoted verbatim.

### Findings

1. **(nit) `crates/cli/src/config.rs:105-106`, `docs/cli.md:502`, `wiki/pages/cli/library-commands/config-library.md:24`**: "Run the command again" is true only when the next run gets another process id.
   - In a fresh pid namespace (a container or sandbox where ctxm starts with the same id every time) with a kept config folder, a left-over at `<file>.<pid>.new` makes every run refuse with the same line.
   - The line then no longer names the step that works, which is removing the left-over. The docs' "(the next run stages under another name)" is untrue in the same way.
   - Before this item the failed run deleted the left-over, so the second run went through.
   - My r1 nit 5 asked for this wording and missed that case.

2. **(nit) `tests/e2e/src/planted_run.rs:12`**: the comment "The shell, from the dev shell's PATH" is probably untrue.
   - Every caller clears the environment (`cli_sandbox.rs:85`, `apply_sandbox.rs:150`).
   - As I read std, a bare program name is then looked up with the child's environment, which has no `PATH`, so the C library's default (`/bin:/usr/bin`) is used. That is the host's `/bin/sh`, as in round 0.
   - The same holds for `apply_sandbox/streams.rs:25`, so the premise of my r1 nit 2 was wrong.
   - The step is now one pattern in both places; only the comment misleads. I could not judge this without running.

3. **(nit) `crates/cli/src/registry.rs:58-65`**: no test fails if `shown(staged)` or `shown(&self.path)` there is printed raw.
   - The registry-frame test uses a plain temp path; the fixer's seed 2 confirms that test passes with the config's escaping removed.
   - The registry's path comes from `HOME` or `XDG_DATA_HOME`, which is outside text.

4. **(nit) `crates/cli/src/registry.rs:60-61`**: the registry's line names no next step (cli.md 6).
   - Round 0 said "remove it and try again"; now nothing says how the project gets registered after an apply that wrote.
   - The older `not_saved` line has the same gap.

5. **(nit) `tests/e2e/tests/cli_config_staged_refusals.rs:24-29`**: `run_with_planted` takes 4 parameters (clean-code 4, rust 3).
   - Related: the staged path leaves the helper through a `let mut staged = PathBuf::new()` filled inside the closure (`:32-38`, and `cli_apply_registry_staged.rs:38-41`).
   - A run that handed back its process id would remove both.

6. **(nit) `crates/server/tests/contract/withheld.rs:80-81`**: the marks `KEY` and `OTHER` are short words with no control.
   - The reply holds the project's temp path (`incoming.rs:110`), whose random name can contain `KEY`. That gives a false failure about once in 60,000 runs, never a false pass.
   - Line `:113` (from main) has the same weakness.
   - The fixer's own proposal (a unique mark beside a plain file) cures both.

Docs: wrong `docs/cli.md` (`ctxm config library`, refusals, line 502) and `wiki/pages/cli/library-commands/config-library.md` — "the next run stages under another name" does not hold where the process id repeats.
Docs: missing in `docs/cli.md` — what `apply` and `unapply` print when the registry cannot be saved, including the taken staged path (the fixer's line; no user doc holds "could not be registered").
Docs: missing in `wiki/pages/testing/e2e/sandboxes.md` — `planted_run.rs` (not in its `covers:`), `Sandbox::prepared` and `ApplySandbox::answering_after_planting`.
Proposed: word the config refusal for a repeating process id too (run again; if it is refused again, remove the named path), and give the registry's line its next step, because the present words name no step that works in a container with a kept home.
Proposed: start the tests' shell by a path resolved from the test process's own `PATH` (in `planted_run.rs` and `apply_sandbox/streams.rs`), because with a cleared environment the lookup most likely falls to the host's `/bin/sh` (nix.md 1); confirm by running first.
Proposed: the fixer's `getIncoming` test with a unique mark and a plain-file control, replacing the `KEY`/`OTHER` words, because those have no control and can match a temp folder's random name.
Proposed: a registry test with an odd `XDG_DATA_HOME` (newline and quote) and a taken staged path, because nothing fails today if the registry's refusal prints its paths raw.
