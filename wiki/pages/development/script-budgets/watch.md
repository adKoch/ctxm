---
covers: [scripts/lib/budget-run.sh, scripts/lib/budget.sh]
reviewed: 2026-11-22
---
# The watch in a budgeted run

The watch is a small shell that `budget-run.sh` leaves in the run's process group; it stops the run when the holder is
gone, and never while the holder lives.

- **When the holder is gone.** The watch looks once a second whether the holder still runs. A holder that was killed
  (KILL, or a kill of its process group, which does not reach the run) or that ended by a failure of its own leaves
  nobody to stop the run: the watch then stops the group as the holder would, TERM, then KILL after the grace.
- **When the group gets TERM.** The watch stays a little past the holder's grace. If the holder is gone when the
  grace is over, it kills what is left, so a holder that dies during a stop (a second Ctrl-C, a KILL) leaves nothing.
  While the holder lives, a TERM it did not send (a `kill 0` inside the run, one to the watch alone) ends nothing
  more: after the grace the watch goes back to watching.
- **Which TERM starts the grace.** Only a TERM that comes while the holder runs moves the start of the grace
  (`note_term`): it may be the holder's stop, whose grace must not be cut short. Once the holder is gone the grace
  keeps its start, or starts at the watch's own TERM. So TERMs repeated inside the group, however often (a member
  that answers TERM with a `kill 0`), cannot put the kill off.
- The watch ignores TERM from before it is forked until its trap is set, and ignores HUP, which the kernel sends a
  suspended run whose holder was killed.

## What must not change
- The watch is forked twice and has no output, so no script's `wait` waits for it and it never holds the run's
  output open.
- TERM is ignored from before the fork until the watch's trap is set.
- The grace is timed with `SECONDS`, never `EPOCHREALTIME`, whose decimal sign follows the locale. It is 5 to 6 s:
  never shorter than the holder's.
- The watch kills only when the holder is gone: a live holder is the only one that stops the run.
- With the holder gone, no signal from inside the group moves the grace.

## Tests
`scripts/lib/tests/budget-holder-kill.test.mjs`: a killed holder, and a run that floods itself with TERM (`tests.md`).
