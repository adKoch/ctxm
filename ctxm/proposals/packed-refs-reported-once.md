# Git adapter: a broken packed-refs on every listing
Proposed by: problem-solver, task `REQ-010-7C-git-store-test-nits` fix round 1.

Decide whether the git adapter should detect a broken `packed-refs` on every listing. Why: libgit2 reports the corrupt file only to the first listing of an opened `Repository`; after that it lists without the packed tags and gives no error. A long-lived `GitLibrary` (such as the server's) would report the failure once, then silently leave packed releases out of every later listing. Probe: `ctxm/tmp/REQ-010-7C-git-store-test-nits/probe-twice.log`. Fixing it would change product behaviour, so it is outside 7C.

Main: possible defect (silent wrong answer on a long-lived server); for the owner with the class B questions.
