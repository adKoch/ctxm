---
id: REQ-010
title: Template versions in the library's git history, used side by side
status: approved (amendment 1 approved 2026-11-20)
owner: adam koc
approved_by: adam koc (chat, 2026-11-18 — "Approve as recommended")
release: 0.8
source: records/discover/business-analysis/REQ-010-template-versions.md (archive; moved into ctxm/ on 2026-11-20: §1-5 unchanged, Goal and notes added by main)
---

# REQ-010: Template versions

Source: the owner on 2026-11-18, answering whether one template can be updated alone (REQ-009 §6.1):
- "Wouldn't that call for versioning? We could have our templates have a history with versioning being just a simple
  increment like 6. When we would introduce changes it would make it into an unversioned snapshot which we would have
  to make into a version manually. We would probably need some library status command to print status and warning
  that some templates have unversioned changes."
- "since we already use git, can't we use it also for our template versions? We would be able to keep using e.g.
  coding@3 and coding@2 in parallel. Our status should also print if a template is inheriting from not the most
  recent versioned. We also need our webui to have a version selector and show the latest version by default"

## 1. Problem
1. A template has no version of its own: a project pins the whole library at one commit (ADR-005), so every template
   of a project moves together and one template cannot be updated alone (REQ-009 §2a.4, held open).
2. A change to a template reaches every project on its next update, finished or not; nothing marks a template as
   released.
3. A template cannot keep using an older version of a template it links (e.g. `coding@2`) while another uses the
   newer one.

## 2. Decisions [DECIDED, owner, 2026-11-18, as recommended: §2.4 option a]
1. **What a version is:** a whole number per template (1, 2, 3 …), stored as a git tag in the library,
   `<template>@<n>`, on the commit that released it. *(Recommended; the owner's "simple increment" and "use git".)*
2. **Unreleased changes:** a template whose files differ from its latest version is *unversioned*; nothing changes
   for projects until it is released. Releasing is explicit: `ctxm template release <name>` tags the next number,
   after showing what changed since the last version. *(Recommended.)*
3. **A link names a version:** `link = "coding@3"`. A link without a version means the latest version at the time
   the linking template is released, written into its released `template.toml` so a version never moves.
   *(Recommended.)* Not proposed: links that always follow the newest version.
4. **Two versions of one template in one project** (a project using `godot-game-dev`, which links `coding@3`, and
   `python`, which links `coding@2`):
   - a. both are flattened as separate layers in link order; where they write the same entry, the later one wins, as
     two different templates do today *(Recommended: "in parallel" as asked; status warns, see 5)*;
   - b. refused until the templates agree on one version;
   - c. the newer version is used for both.
5. **Status warnings:** `ctxm library status` lists templates with unversioned changes and links to a version that is
   not the latest; `ctxm status` in a project says when a template it uses, or one they link, has a newer version.
   *(Recommended.)*
6. **Projects pin versions:** a project records each template's version instead of one library commit;
   `ctxm update` moves every template to its latest version, `ctxm update <template>` only that one (closes REQ-009
   §2a.4). *(Recommended.)*
7. **Web UI:** a version selector on a template's page, showing the latest version by default; earlier versions are
   read-only. *(Recommended; the owner's words.)*
8. **Existing libraries:** a template with no tag counts as unversioned at version 0; the first release makes it
   version 1. Projects pinned to a commit keep working until their next update. *(Recommended.)*

## 3. Constraints [APPROVED, owner, 2026-11-18]
- Offline and local-first as today: versions are local git tags; pushing them is the later hosted server's.
- A released version never changes: its tag never moves, and a release with no change is refused.
- No change to how files merge; only which version of a template is read.

## 4. Acceptance [APPROVED, owner, 2026-11-18]
```gherkin
Scenario: a template is released
  Given coding with changes since coding@2
  When the owner runs ctxm template release coding
  Then the review shows the changes since coding@2, and coding@3 is tagged

Scenario: library status warns
  Given coding with unreleased changes, and python linking coding@2 while coding@3 exists
  When the owner runs ctxm library status
  Then coding is listed as unversioned and python as linking an older coding

Scenario: two versions side by side
  Given godot-game-dev linking coding@3 and python linking coding@2, both applied to a project
  When the project is planned
  Then both versions are read, the later one wins where they write the same entry, and ctxm status names the older
    link

Scenario: one template updated alone
  Given a project with game-code@4 and nix@2, and nix@3 released
  When the owner runs ctxm update nix
  Then only nix moves to version 3

Scenario: the web UI shows the latest version
  When the owner opens a template's page
  Then the latest version is shown, and a selector lists every version
```

## 5. Out of scope
- Pushing tags to a hosted server, and version ranges (`coding@>=2`).
- Branches per template.

## Goal
Each template has released versions of its own, so a project can update one template alone, a template can keep
linking an older version of another, and nothing reaches projects before it is released.

## Notes on feel and risk
- Risk: the lock and the registry change shape (versions per template instead of one commit); projects made by 0.7
  must keep working until their next update (§2.8).
- Feel: the owner reads versions as small numbers (`coding@3`); every message names them that way.

## Amendment 1 (approved by the owner 2026-11-20: "Approve")
Source: the owner's answers to the REQ-010 doc map's questions, `ctxm/discussions/2026-11-20-migration-and-0-8.md`.
Replaces the parts of §2 named below; the rest of §2-5 stands.

1. **Version form (replaces §2.1, §2.2's "tags the next number", §2.8's "version 0").** A version is `x.y` with an
   optional suffix: `2.0`, `2.1-a`, `2.1-b`. It is stored as the git tag `<template>@<version>` on the commit that
   released it. The owner names the version when releasing (`ctxm template release coding 2.1-b`); a version that
   exists is refused. A template name may contain `@`; in `<name>@<version>` only the last `@` separates the version, and a version never contains `@` (owner, 2026-11-20, replacing "as suggested" on map question 1). A name whose last `@`-part looks like a version is allowed; such a template is then always written with its version (`team@2.0@1.1`), since `team@2.0` reads as `team` at 2.0.
2. **Order (new).** Versions are ordered by `x.y` as numbers, highest first; versions with the same `x.y` are ordered
   by when they were released, newest first. Example from the owner: 2.0 released last, 2.1-a first, 2.1-b between
   → order 2.1-b, 2.1-a, 2.0. The first in this order is the *latest*. Every view and status message uses this order.
3. **Choosing a version (extends §2.6).** Applying or updating a template uses the latest version unless one is named:
   `ctxm apply coding@2.1-a`, `ctxm update coding@2.0` (also to an older one). A link without a version means the
   latest at the time the linking template is released (§2.3 unchanged in meaning).
4. **Pinning to a commit (extends §2.8).** A project may pin a template to a library commit instead of a version
   ("just in case"); status names such a pin as a commit, not a version. Projects pinned to one commit by 0.7 move to
   per-template versions on their next update.
5. **Release with no change (main, as the owner asked).** Refused with exit code 1 (an error: nothing written, one `error:` line saying there is nothing to release). Changed from 2 on 2026-11-20: code 2 means "finished, conflicts left to resolve" in the CLI and the API contract (`conflicts-left`), which a refusal is not.

### Acceptance added
```gherkin
Scenario: versions are ordered by number, then by release time
  Given coding@2.1-a released first, coding@2.1-b next, coding@2.0 last
  When the owner lists coding's versions
  Then the order is 2.1-b, 2.1-a, 2.0, and 2.1-b is the latest

Scenario: a named version is applied
  Given coding@2.1-b is the latest
  When the owner runs ctxm update coding@2.0
  Then the project's coding moves to 2.0

Scenario: a template pinned to a commit
  When the owner pins nix to a library commit
  Then ctxm status names nix's pin as that commit, not a version
```

### Decided in this amendment (owner, 2026-11-20)
- a. Numbers: `x.y` or `x.y.z` ("x.y or x.y.z"); ordering compares every number (a missing third number counts as 0).
- b. A suffix holds letters, digits, `-` and `.` ("Letters, digits, - and ."); anything else is refused.
- c. A version without a suffix is ordered like the others: same numbers by release time, newest first ("Like the
  others").
- d. Two versions of one template writing one entry: "later wins, but we need to report a warning about the
  situation, ideally we also check if some newer version of this dependency solves this dependency issue and
  mention that". So: two layers, the later wins (§2.4a); the plan and `ctxm status` warn, naming the entry and both
  versions; and, where a newer version of the older-linked template's linker would remove the clash, the warning
  says which.
- e. The command form for pinning to a commit is the planner's and workers' to propose (CLI rules apply).

```gherkin
Scenario: two versions write one entry
  Given godot-game-dev linking coding@3 and python linking coding@2, both writing the same entry
  When the project is planned
  Then the later layer's entry is used, and a warning names the entry, both versions, and any newer released
    version that would remove the clash
```

### Decided after the re-map (2026-11-20)
Owner:
- f. A template never released shows as "unreleased" in `ctxm status` and `ctxm library status`; a project uses it
  only through a commit pin.
- g. A version and a commit pin of one template writing one entry: warned the same way as two versions; the later
  layer (link order) wins.
- h. Updating to an older version: the plan marks the template's line as a downgrade; the normal question stays the
  only confirmation.
main, within the set:
- i. Template names keep today's character rules; only `@` is newly allowed.
- j. `ctxm update` with no version goes to the latest; with one named, to that one (item 3).
- k. "The same entry" is the same fragment and target, as files merge today (§3).
- l. A link written as a version at release stays on it when a later release becomes the latest (§2.3, §3).

## Behaviours (owner, 2026-11-20: "Take suggestions", from the doc map)
`release-template` (cli, core, library-git), `check-library-versions` (cli, core, library-git),
`check-project-versions` (cli, core), `use-two-versions` (core), `update-one-template` (cli, core, library-git),
`choose-template-version` (web, server, core), `pin-template-to-commit` (cli, core, library-git).
