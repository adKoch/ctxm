# One pass over the tags for all templates
Proposed by: inspector, task REQ-010-3C-git-tags r1 (2026-11-22)

Proposed: a single pass over the tags that answers for all templates — 3F lists per template and each call walks every tag (finding 9).

Also (standard-worker, `REQ-010-3F-library-status-core`, 2026-11-27): the library status calls `list_releases` once per template, and each walks every tag file, so the status costs one walk per template.

Also (inspector, 3F r1): `library_warnings` walks every tag once per template, plus once per versionless link through `changed_since`.
