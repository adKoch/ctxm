---
id:
title: "Install: say when another ctxm comes earlier on the PATH"
status: became TSK-116
requirement: REQ-005
release: 0.5
milestone: 2
branch:
depends_on: [TSK-110]
scope: [scripts/install.sh, docs/packaging.md, wiki/pages/development/packaging/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-110 reviewer
approved_by:
---
## Goal
`scripts/install.sh` says the target folder "is on your PATH" when the folder is listed, even if another `ctxm`
(for example `~/.nix-profile/bin/ctxm` from the documented `nix profile` route) comes earlier and is the one that
runs. The message should tell the user which `ctxm` will run. Also, a failed build into a new folder leaves that
empty folder behind; nothing should be left (TSK-110 reviewer suggestions 1 and 2).

## Acceptance criteria
```gherkin
Scenario: an earlier ctxm on the PATH is named
  Given another ctxm earlier on the PATH than the target folder
  When I run scripts/install.sh
  Then it installs and says that the other ctxm runs first, naming its path

Scenario: a failed build leaves nothing
  Given a target folder that does not exist and a build that fails
  When I run the script
  Then it exits non-zero and the folder was not created
```
