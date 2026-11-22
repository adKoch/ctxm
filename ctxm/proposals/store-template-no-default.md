# Remove LibraryWriter::store_template's default body
Proposed by: foundation-worker, task REQ-010-3B-versions-port (2026-11-22)

Proposed: remove the default body of `LibraryWriter::store_template` — why: the git library has implemented it since TSK-082, and a default body on a port hides a missing implementation.
