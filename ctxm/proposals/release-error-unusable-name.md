# A named ReleaseError for a name unusable in a tag
Proposed by: foundation-worker, task REQ-010-3B-versions-port (2026-11-22)

Proposed: a named `ReleaseError` variant, added in the core before 3G, for a template name the store cannot use in a release's name — why: 3G works in library-git and cannot add it; otherwise the owner sees "the library could not be written".
