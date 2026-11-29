---
covers: [crates/core/src/library/version.rs, crates/core/src/library/version/**, crates/core/src/library/tests/version_grammar.rs, crates/core/src/library/tests/version_order.rs, crates/core/src/library/tests/version_reference.rs, crates/core/src/library/tests/version_support.rs]
reviewed: 2026-11-27
---
# Extending the version model

Where to start reading the version code, how to add a refusal, a reader of `<name>@<version>` or a record that needs the
order, and what a change must keep.

## Reading order
1. `version.rs`: `Version`, then `Version::parse` and the checks it calls, in call order.
2. `version/problem.rs`: the reasons and the one message.
3. `version/reference.rs`: `TemplateReference`, the only split at `@` for a version.
4. `version/order.rs`: `ReleaseTime` and `ReleaseRank`.
5. The tests in `crates/core/src/library/tests/`: `version_grammar.rs`, `version_reference.rs`, `version_order.rs`; each
   opens with the break it catches. `version_support.rs` holds the builder `version("2.1-a")` for any core test.

## Adding a refusal
The `.lock` ending is the worked example, added in a commit of its own that touches exactly these four places
(`LockEnding`, `ends_like_a_lock_file`, `a_version_ending_like_a_git_lock_file_is_refused`):
1. A variant of `VersionProblem` with a sentence saying what a version must be.
2. Its check, called from `read_version` after the checks it relies on.
3. A test in `version_grammar.rs` that sends the abuse case and expects the variant, with the accepted look-alikes
   beside it.
4. Its row in `refusals.md`.

A refusal narrows what the owner approved ("x.y or x.y.z", "Letters, digits, - and ."), so it is the owner's decision
unless git would refuse the tag anyway.

## Adding a reader of `<name>@<version>`
A command-line argument, a field of the lock or of the API (a link in a `template.toml` is read by `EntryChecker::link`,
`links/`):
- call `TemplateReference::parse`, then use `name()` and `version()`; where a version is required, refuse `None` there;
- to write one, print `TemplateReference::at(name, version)`;
- where the version comes alone (`template release <name> <version>`), call `Version::parse`;
- print `VersionError` and `LibraryError` as they are: they escape the text and stay on one line.

## Adding a record that needs the order
A listed version with its commit, or a pin: give it a rank with `ReleaseRank::of(&version, released_at)` and sort by it
with `sort_by_cached_key` (a rank holds the version's text, so it is built once per record); the first is the latest.
Between two releases the smaller rank is the later one, so a move to a greater rank is a downgrade.

## What must not change
- A text is refused, never repaired: no trimming, case folding or dropped zero. A version prints as it was written.
- Every accepted version is a valid part of a git tag name: no `@`, `/`, `\`, whitespace or character git reads
  specially. The probe is `git check-ref-format refs/tags/coding@<version>` over every accepted text of an alphabet.
- `Version` gets no `Ord`: equal numbers are ordered by release time, and nothing sorts versions as text.
- Only `reference.rs` splits at `@` for a version; `forked-from` stays `<name>@<commit>`.
- The last part after `@` is a version only when `Version::parse` accepts it: no second, looser test of what looks like
  one.
- `TemplateReference` gets no way to build a name without a version from parts: `team@2.0` alone must stay `team` at
  2.0. A bare name that may end in `@<version>` is a `TemplateName` (`port/reading.md`).
- The module stays pure: no clock and no store. A release time comes in from the versions port.
- Each refusal keeps its abuse test (`.claude/rules/network-security.md`, rules 13 and 14).
