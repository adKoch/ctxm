# Wiki edits: a bullet inserted in a list can steal the previous bullet's continuation lines

TSK-164 (2026-11-19): a new bullet was added to `wiki/pages/development/packaging/versions.md` above the indented last
line of the previous bullet, so that line ("`scripts/check-api.sh` does not compare it with the program's.") became
part of the new bullet and its "it" changed meaning. `scripts/check-wiki.sh` does not catch this. When reviewing a
wiki diff that adds a list item, read the whole list after the change, not only the hunk.
