---
covers: [crates/core/src/library/release_plan.rs, crates/core/src/library/release_plan/version_check.rs, crates/core/src/library/release_plan/error.rs, crates/core/src/library/releases/writer.rs]
reviewed: 2026-11-27
---
# Refusals of a release plan

The checks `plan_release` runs, in order, each with the refusal it gives, and the one refusal only the store can give
(`README.md`).

The first check that fails names the refusal:
1. the version (`Version::parse`) and the name (`TemplateName::parse`);
2. a local template of that name (`LibraryError::UnknownTemplate`);
3. no release of the version as written (`AlreadyReleased`), and none that reads as it (`ReadsAsReleased`): equal
   numbers, a missing third counting as 0, suffixes equal but for case. `2.1-A` beside `2.1-a` would make two tags a
   case-ignoring filesystem takes for one file (3A review note); `2.1.0` beside `2.1`, either way, and `2.0.0` beside
   `2.0` are refused too (main's decision on 3E, inside the set: 3A's readings left it to 3E);
4. each link without a version gets its template's latest (`Releases::latest`); a link to another template the library
   holds that was never released is `UnreleasedLink`; a link to no template, or to the template itself before its first
   release, stays as written for check 5 (`UnknownTemplate`, `Cycle`); a released text that does not read back with only
   those links changed is `LinksUnwritable`;
5. the released template flattens over the library as it is now (flattening's own refusal);
6. a release that changes no file after a version exists is `NothingChanged`.

Every `ReleasePlanError` prints as one line ending in "nothing was written", names escaped; a front end prints it as it
is.

## The name the library cannot use
`ReleaseError::UnusableName { template, version, reason }` is the store's refusal of a release name it cannot hold; its
`reason` is a boxed `NameRefusal`: `ReferenceRules` (git's rules for a tag name), `BesideRelease { template, version }`
(`team@2.0/more@1.0` beside `team@2.0`) or `BesideTag { tag }` (`group/inner@1.0` beside a tag `group` that is no
release). Only the adapter knows its rules, so the plan never refuses it; the store does, before writing anything.

Tests: `crates/core/src/library/tests/release_plan_refusals.rs`, `release_plan_link_refusals.rs`,
`release_plan_writes.rs`; the read-back guard in `release_plan/link_text/tests.rs`.
