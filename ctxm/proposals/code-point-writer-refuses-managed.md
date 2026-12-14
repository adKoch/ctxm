# Should scripts/write-code-point.sh refuse .git/, .ctxm/ and ctxm-managed files?
Proposed by: inspector, task `REQ-012-7M-code-point-writer` (inspection 1, finding 4).

Proposed: bring to the owner whether `scripts/write-code-point.sh` should refuse `.git/`, `.ctxm/` and ctxm-managed files. As written it is a reviewed write path into all three that the edit hook does not see, and the plan's abuse cases do not name them.
