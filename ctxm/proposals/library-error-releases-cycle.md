# Break library::error <-> library::releases import
Proposed by: inspector, task `REQ-010-7A-commit-pin-one-route` r1.

Break the `library::error` ↔ `library::releases` mutual import that remains (`error.rs:14` takes `CommitPinRefusal`, `releases/listing.rs:9` takes `LibraryError`) — it was there before the item and is outside the pair the item names.
