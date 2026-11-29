---
covers: [crates/core/src/library/releases/commit_pin.rs, crates/core/src/library/releases/store.rs, crates/core/src/library/names.rs, crates/core/src/library/tests/commit_pin_words.rs, crates/core/src/update/pinned.rs, crates/cli/src/commands/unapply/taking_out.rs, crates/core/src/unapply/template.rs]
reviewed: 2026-11-29
---
# Commit pins and their refusals

How the core opens the commit a template is pinned to, and the one place a refusal of it is worded (REQ-010 A1.4, 4K).

- **Rule (REQ-010 A1.4):** a commit pin the library cannot open is refused naming the template that holds it, and
  nothing is written.
- The refused commit is echoed escaped and cut, so a request's value cannot flood the line
  (`.claude/rules/network-security.md` 3).

## Opening (`commit_pin.rs`)
`CommitPin { template, commit, origin }.open(store)` calls `open_commit` and gives the library at the commit with its
full id, or `PinOpenError`: `Refused(CommitPinRefusal)`, or `Store` when the store cannot answer. `origin` says where
the commit came from:
- `Asked`: `--commit` or a request (`apply::commit_pin`, used by apply, draft add and update), refused as
  `LibraryError::CommitPin`, as `ApplyError::Library` (an update carries it as `UpdateError::Plan`).
- `Recorded`: a pin the lock or the draft holds, resolved by `full_commit_id(store, template, commit)` for every
  template read at a commit other than the one the library is opened at (`update/pinned.rs`: the templates that
  stay in an update, every template left after the first in `unapply --template`, a draft's pins), refused as the
  same `LibraryError::CommitPin`: a caller matches one variant for a refused pin, and `origin` says which. The server
  keeps `library-unreadable` for it where a `StoreError` had it, and a plan's refusal stays `plan-refused`. The
  template taken out is read at its pin only to find the defaults it gave (`unapply/template.rs`, `defaults_of`); a
  refusal there is left out, not shown.

A commit already resolved to its full id (`ReadFrom::Commit`, `open_commit_pinned`) that the store lost since is still
a `StoreError`: it names no template, as it is the store failing within one run.

## The words (`CommitPinRefusal`)
`template <t>: ` and then, by `CommitProblem` (`NotHeld`, `Ambiguous`, `NotACommitId`):
- Asked: `the library holds no commit <c>; name a commit by its id, ...`, `the commit id "<c>" is ambiguous in the
  library; use more digits`, `<c> is not a commit id (4 to 40 hexadecimal digits); name a commit by its id, ...`.
- Recorded: `the project pins the template to the commit <c>, which the library does not hold; restore that commit
  from a copy of the library`, `... the commit id "<c>", which is ambiguous in the library; write the pin with more
  digits`, `... <c>, which is not a commit id ...; write the pin as a commit id`. The opening says why the template
  is named when the user named another.

`NotACommitId` is made only by an adapter that reads the commit itself (the CLI, below); `CommitPin::open` never
gives it. The ambiguous sentence of `Asked` is one function in the port, `ambiguous_commit` (`releases/store.rs`),
the Display of `OpenCommitError::Ambiguous`; `commit_pin` takes it from there, so the port imports nothing from the
refusal built on it. `Names` (the escaped, raw and one-line forms) lives in `library/names.rs`, so `library::error`
and `commit_pin` do not import each other.

The template is escaped; the commit is cut at 64 printed characters, escapes counted (`escaped_within`, as `--yes`
echoes a plan identifier). `message(Names)` gives the raw form for a porcelain field (`LibraryError::raw_message`).

## Adapters
The CLI's `unapply --template` opens the git library at the first template left's pin (`GitLibrary::open_at`) and
maps its `UnknownCommit`, `AmbiguousCommit` and `NotACommitId` onto a recorded `CommitPin` (`pin_refused`,
`../../../../cli/unapply-command/taking-out.md`); `NotARepository` is not a pin refusal. A lock pin that is no commit
id is refused earlier, when the lock is read (`PinProblem::NotACommitId`).

Tests: the words, `library/tests/commit_pin_words.rs`; the refusals, `apply/tests/pinned_refusals.rs` and
`update/tests/pin_refusals.rs`; through the binary `tests/e2e/tests/cli_pin_refusals_name_template.rs` and
`cli_pin_object_ids.rs`; the API, `crates/server/tests/contract/draft_commit_pins.rs`.
