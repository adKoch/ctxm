---
covers: []
reviewed: 2026-11-27
---
# Version terms

The terms for template versions, releases and the library's version warnings, with where each is defined (REQ-010).

- **version** — a template's released state, `x.y` or `x.y.z` with an optional suffix (`2.1-a`), named by the owner
  and kept as the git tag `<template>@<version>` on the commit that released it; one spelling per version
  (REQ-010 A1.1). Not a commit: a pin to a commit is `<template>@<commit>` (`forked-from`), never a version.
- **release** — one version of a template with its commit and release time; to *release* is to commit the template's
  `template.toml` with its links written as versions and tag that commit (REQ-010 §2.2, behaviour `release-template`).
- **latest** — the first version in the order: the highest numbers, then the newest release time; what a link without
  a version follows (REQ-010 A1.2).
- **library warning** — what `ctxm library status` says of a template, one fixed word each (REQ-010 §2.5): `unreleased`
  (never released), `unversioned` (its files differ from its latest version, by `edited` or `newer-links`),
  `links-older` (it links a version of another template that is not the latest), `unreadable` (the status could not
  read it; listed, and the status goes on, owner on Q-O18).
