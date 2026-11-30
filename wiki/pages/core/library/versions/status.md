---
covers: [crates/core/src/library/status.rs, crates/core/src/library/status/**, crates/core/src/library/release_plan/changed.rs, crates/core/src/library/tests/library_status.rs, crates/core/src/library/tests/library_status/**]
reviewed: 2026-11-29
---
# Library status

What the core says about the versions of the library's templates: the facts `ctxm library status` prints (REQ-010 §2.5,
f; behaviour `check-library-versions`). Nothing is written.

- **Rule (REQ-010 f):** a template never released is *unreleased*.
- **Rule (REQ-010 §2.2):** a template whose files differ from its latest version is *unversioned*.
- **Rule (REQ-010 §2.5):** a template that links a version of another that is not the latest *links an older version*.
- **Rule (owner, Q-O18 "List and go on"):** a template the status cannot read is *unreadable*, and the others are still
  listed.

`library_warnings(library)` gives a `Vec<LibraryWarning>`: the templates in name order, each with its release state
first (`Unreleased` or `Unversioned { latest, change }`), then its `LinksOlder { linked, links, latest }`, by linked
template and then the older version nearest the latest first, each once; or `Unreadable { error }` alone. Each has a
fixed word from `LibraryWarning::name()` in `words/warning.rs` (`unreleased`, `unversioned`, `links-older`,
`unreadable`) and a
one-line sentence from `Display`, names escaped.

## How each is found
- Every template's releases are listed by its whole name (`Releases::of_template`: `team@2.0` is a template, not `team`
  at 2.0), all from one listing (`ListedOnce`, `port/listing-all.md`).
- **Unversioned** is `release_plan::changed_since`: the review a release plan holds is not empty, the template's links
  without a version written as the latest versions first. So a template that links another without a version is
  unversioned once the other has a newer version: releasing it would change its `template.toml`. A link that cannot be
  written that way (`LinksRefused::Unreleased`, `Unwritable`) is compared as written; a library error passes on.
- `change` is `NewerLinks` when the template, its links without a version written as its latest release links them, is
  that release (`release_plan::only_links_moved`; a link the release left without a version too is compared as written,
  so a template with only such links is `Edited`): the owner changed nothing, and the line says its links would be
  released at newer versions. Otherwise `Edited`.
- **Links an older version** reads each template's links as flattening does (`EntryChecker::link`). A link without a
  version follows the latest, and a link to a version the template lacks is flattening's refusal (`UnknownVersion`);
  neither is a warning. A linked template released, then removed or renamed, is still compared with its releases.

## What is listed, and what ends the status
- **Listed as unreadable**, the others following: a `template.toml` that is not a valid template, as it is now or at its
  latest release (`Unreadable`, `InvalidEntry`, `InvalidVariable`), and a link whose name is refused (`InvalidEntry`).
  The line names the template once, then what is wrong inside it (`problem_inside`, `Names::OneLine`): names escaped, a
  TOML message escaped whole (`\\`, `\n`), the core's own words as written.
- **Not a failure:** a link to a missing version or template, or one that cannot be written as a version.
- **Ends the status** with its error: a store that cannot be read (a release whose commit is lost included), and a
  template name the store gives that is refused.

## Adding a warning
1. A variant of `LibraryWarning` (`status/warning.rs`) with its sentence in `Display`.
2. Its word in `LibraryWarning::name` (`words/warning.rs`), then every place
   `../../../architecture/shared-words/README.md` lists.
3. Its check as a module of its own under `status/`, called from `library_warnings` in the order of the list above.
4. A test in `library_status.rs` or a module of it, with the look-alike that is not warned about beside it.

Tests: `crates/core/src/library/tests/library_status.rs` and `library_status/`.
