# browser-root-git-ceiling

Proposed by: inspector, task v0.8-T5-defects (inspection r1).

Proposed: set a ceiling for git's repository discovery (`GIT_CEILING_DIRECTORIES` at the root's folder) in `Root.environment()`. Every fixture's `git -C lib` runs inside this checkout, and a root whose library was never made would otherwise commit into, or read from, the project's own repository. This changes the environment of every driver and of `ctxm serve`, so it is outside this item.
