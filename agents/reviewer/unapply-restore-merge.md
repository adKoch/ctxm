# Unapply restore merge (from the TSK-034 review, 2026-10-12)

- The unapply's 3-way merge has theirs = the stored base, which never has the template's headings. So for a
  Markdown file the template added a section to, the headings differ and the Markdown handler always falls back to
  the whole-text line merge: an edit on the user's line right before the template's appended part conflicts
  (`Keep(Conflict)`), even though the template did not touch that line. Safe (nothing lost, original held), but
  worth probing when the Markdown handler or unapply changes.
- The original's executable flag is not stored; a restored file keeps the flag on disk (writes never clear a bit).
  Only an original that was already executable is tested.
- Held files (`Keep(Conflict | Deleted)`) keep their template listed in the lock; a `File` request never drops the
  template, so unapplying every file one by one leaves a template with no files in the lock.
