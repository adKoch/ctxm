---
covers: [crates/core/src/library/version.rs, crates/core/src/library/version/**]
reviewed: 2026-11-27
---
# Template versions

What a version of a template is, how a template's versions are ordered and how `<name>@<version>` is read in links, arguments and git tags (REQ-010 amendment 1). The grammar, order and reference are pure code.

| Item | What it covers |
|---|---|
| `refusals.md` | Every refused version text, its problem, refusals no requirement names |
| `extending.md` | Reading order; adding a refusal, a reader of `<name>@<version>` or an ordered record; what must not change |
| `port/` | The versions port: listing releases, reading at a version or a commit, storing a release |
| `links/` | Flattening, the lineage and readers following a versioned link |
| `releasing/` | Planning a release: refusals, review, identifier |
| `status.md` | Library warnings |
| `two-versions.md` | One template at two pins, the clash warning, `flatten_at` |
| `two-versions-extending.md` | Showing the warning, a pin form, a remedy |

## Grammar
`Version::parse` reads a version or says why not (`VersionError`, holding a `VersionProblem`). It refuses, never repairs: one version has one spelling, printed as written.
- **Rule (REQ-010 A1.1, a):** a version is `x.y` or `x.y.z` with an optional suffix: `2.0`, `2.1.3`, `2.1-a`.
- **Rule (REQ-010 b):** a suffix holds letters, digits, `-` and `.`; anything else is refused.
- **Rule (REQ-010 A1.1):** a version never contains `@`.

The suffix follows the first `-`; its letters and digits are ASCII, and no part between its dots is empty.

## Order and latest
- **Rule (REQ-010 A1.2, a, c):** versions are ordered by their numbers, highest first, a missing third number counting as 0; versions with equal numbers by release time, newest first, with or without a suffix. The first is the *latest*; every list and status message uses this order.

`ReleaseRank::of(&version, released_at)` is the sort key (`sort_by_cached_key`: a rank holds the version's text); a greater rank is an older release. `ReleaseTime` is seconds since the Unix epoch. `Version` has no order of its own. Equal numbers released in one second: the later text first, so the list never depends on how a store names its tags.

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

The last part is the version only when `Version::parse` accepts it; otherwise the whole text is the name, and a mistyped version reads as a template that does not exist. The name is checked by `check_relative` (`../templates/template-toml.md`); a refusal is `LibraryError::InvalidName`, naming the name without the version, cut at 255 characters, and the version read (`version`). A template named `team@2.0` can only be written with a version.

`forked-from` keeps its own `<name>@<commit>` (`../lineage.md`). A commit id has no dot and a version always has one, so neither reads as the other.

## The tag
A release is the git tag `<template>@<version>` on the commit that released it (REQ-010 A1.1): the text of `TemplateReference::at(name, version)`. Tags are read by `parse`, keeping those with a version. The grammar keeps the version within git's tag rules; a name may still hold what git refuses (a space, `~`, a `.lock` segment end), which the store refuses (`releasing/refusals.md`). A tag is never followed as a pin (`../storage-and-pins.md`).

Tests: `crates/core/src/library/tests/version_reference.rs`, `version_order.rs`.
