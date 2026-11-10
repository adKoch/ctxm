---
id:
title: "scripts/install.sh takes --help as the target folder"
status: became TSK-123
requirement: REQ-005
release:
milestone:
branch:
depends_on: []
scope: [scripts/install.sh, docs/packaging.md, docs/scripts.md, wiki/pages/development/packaging/install.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - Leader (2026-11-10, while drafting REL-v0.5.0-rc.1)
approved_by:
---
## Goal
`scripts/install.sh --help` builds ctxm and installs it into a new folder named `--help` in the current folder ("installed ctxm 0.4.0: <checkout>/--help/ctxm"). Any argument that starts with `-` is taken as the folder, so a user who asks for help gets a stray folder and a binary instead. Outcome wanted: `--help` / `-h` print the usage and change nothing; another argument starting with `-` is refused with the usage, nothing built or written.

## Acceptance criteria
```gherkin
Scenario: asking for help changes nothing
  When I run scripts/install.sh --help (or -h)
  Then it prints the usage, exits 0, builds nothing and creates no folder

Scenario: an unknown option is refused
  When I run scripts/install.sh --target x
  Then it exits 1 naming the option, and creates no folder
```

## Release notes
- `scripts/install.sh --help` prints its usage instead of installing into a folder named `--help`.
