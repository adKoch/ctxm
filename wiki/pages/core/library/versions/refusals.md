---
covers: [crates/core/src/library/version.rs, crates/core/src/library/version/problem.rs, crates/core/src/library/tests/version_grammar.rs]
reviewed: 2026-11-27
---
# Refused versions

Every text `Version::parse` refuses, with the `VersionProblem` that names why; a version becomes part of a git tag name,
so this is a boundary check (`../../../security/trust-boundaries.md`).

| Refused | Examples | `VersionProblem` |
|---|---|---|
| an empty text | | `Empty` |
| a character other than ASCII letters, ASCII digits, `.` and `-` | `2.0/../x`, `/`, `\`, `2.0@1`, a space, a control character, `~ ^ : ? * [`, digits of other scripts | `ForbiddenCharacter` |
| more than 64 characters | | `TooLong` |
| not two or three numbers before the suffix | `.`, `..`, `2`, `2.0.0.0`, `-2.0`, `2.1a` | `NotNumbers` |
| a leading zero | `2.01` | `LeadingZero` |
| a number above 4294967295 | | `NumberTooLarge` |
| an empty suffix | `2.0-` | `EmptySuffix` |
| an empty part of the suffix before, between or after dots | `2.0-a..b`, `2.0-a.` | `EmptySuffixPart` |
| an ending in `.lock`, in any case | `2.0-x.lock`, `2.0-x.LOCK` | `LockEnding` |

- The checks run in the table's order, the three number checks on each number in turn, and the first that fails names
  the problem. The suffix starts at the first `-`.
- Four refusals are choices of the first build that no requirement names: letters of other scripts (they can pass for
  ASCII ones), a leading zero (`2.01` would be a second tag for `2.1`), the 64-character cap (it holds any version an
  owner writes and keeps a refusal short; it does not bound the tag's file name, which holds the template's name too)
  and an empty suffix part (git refuses `..` and a closing dot in a tag name). The `.lock` ending is git's own refusal;
  counting any case is this build's choice, for filesystems that ignore case.
- `2.1` and `2.1.0` are two versions with equal numbers: both forms are approved, and each is its own tag.
- `VersionError` prints `version `...` is refused: <why>` on one line, the text escaped by `escaped` and cut at 64
  characters; `problem()` gives the reason alone.
- A version that follows a name (`coding@2.0-`) is not refused here: the text reads as a name (`README.md`).

Tests: `crates/core/src/library/tests/version_grammar.rs`, one per row, each opening with the break it catches. Adding a
refusal: `extending.md`.
