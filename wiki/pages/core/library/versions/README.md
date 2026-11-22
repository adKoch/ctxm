---
covers: [crates/core/src/library/version.rs, crates/core/src/library/version/**]
reviewed: 2026-11-22
---
# Template versions

What a version of a template is, how a template's versions are ordered and how `<name>@<version>` is read in links, arguments and git tags (REQ-010 amendment 1). Built so far: the grammar, the order and the reference, pure code in `crates/core/src/library/version.rs`, and the port (`port/`); no adapter implements it yet.

| Item | What it covers |
|---|---|
| `refusals.md` | Every text refused as a version, the named problem of each, and which refusals no requirement names |
| `extending.md` | The reading order; adding a refusal, a reader of `<name>@<version>` or a record that needs the order; what must not change |
| `port/` | The versions port: listing releases, reading the library at a version or a commit, storing a release |

## Grammar
`Version::parse` reads a version or says why not (`VersionError`, holding a `VersionProblem`). It refuses, never repairs, so one version has one spelling and prints as it was written.
- **Rule (REQ-010 A1.1, a):** a version is `x.y` or `x.y.z` with an optional suffix: `2.0`, `2.1.3`, `2.1-a`.
- **Rule (REQ-010 b):** a suffix holds letters, digits, `-` and `.`; anything else is refused.
- **Rule (REQ-010 A1.1):** a version never contains `@`.

The suffix follows the first `-`; its letters and digits are ASCII, and no part between its dots is empty.

## Order and latest
- **Rule (REQ-010 A1.2, a, c):** versions are ordered by their numbers, highest first, a missing third number counting as 0; versions with equal numbers by release time, newest first, with or without a suffix. The first is the *latest*; every list and status message uses this order.

`ReleaseRank::of(&version, released_at)` is the sort key: sort by it and the first is the latest; a greater rank is an older release. `ReleaseTime` is seconds since the Unix epoch. Released 2.1-a, then 2.1-b, then 2.0, the order is 2.1-b, 2.1-a, 2.0. `Version` has no order of its own. Equal numbers released in the same second: the later text first, a choice that keeps the list the same however a store names its tags.

## `<name>@<version>`
- **Rule (REQ-010 A1.1, i):** a template name may contain `@`; only the last `@` separates the version.

`TemplateReference::parse` reads a link, an argument or a tag name:

| Text | Name | Version |
|---|---|---|
| `coding` | `coding` | none |
| `coding@2.1-a` | `coding` | `2.1-a` |
| `team@2.0@1.1` | `team@2.0` | `1.1` |
| `team@2.0` | `team` | `2.0` |
| `team@core`, `coding@2.0-` | the whole text | none |

The last part is the version only when `Version::parse` accepts it; otherwise the whole text is the name, so a mistyped version reads as a template that does not exist. The name is then checked by `check_relative` (`../templates/template-toml.md`); a refusal is `LibraryError::InvalidName`. A template named `team@2.0` can only be written with a version: no reference to it without one can be built.

`forked-from` keeps its own `<name>@<commit>` (`../lineage.md`). A commit id has no dot and a version always has one, so neither reads as the other.

## The tag
A release is the git tag `<template>@<version>` on the commit that released it (REQ-010 A1.1): the text of `TemplateReference::at(name, version)`. Reading tags is `parse`, keeping those with a version. The grammar keeps the version within what git accepts in a tag name; a template's name may still hold what git refuses there (a space, `~`, a segment ending in `.lock`), so the adapter must refuse such a release. A tag is never followed as a pin (`../storage-and-pins.md`).

Tests: `crates/core/src/library/tests/version_reference.rs`, `version_order.rs`.
