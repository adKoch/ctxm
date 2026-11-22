# shellcheck shell=bash
# The first process of a budgeted run, started by run_within_budget (budget.sh) as the first member of the run's
# process group, with INT and QUIT at their defaults:
#   bash budget-run.sh <holder pid> <command> [argument ...]
# It leaves a watch in the group, then becomes the command. The watch backs the holder up, and never stops the run
# while the holder lives:
# - a KILL of the holder, or a kill of the holder's process group, does not reach this group and leaves no holder to
#   stop it; the watch then stops the group itself;
# - when the group gets TERM, the watch stays a little past the holder's grace. If the holder is gone at the end of
#   the grace, it kills what is left, so a holder that dies in the middle of its stop leaves nothing behind. A TERM
#   the holder did not send (a `kill 0` inside the run, or one to the watch alone) ends nothing more while the
#   holder lives, and does not put the kill off once it is gone.
set -euo pipefail
# shellcheck source=budget.sh
source "$(dirname "${BASH_SOURCE[0]}")/budget.sh"
readonly HOLDER=$1
shift
# How long the watch stays after a TERM: past the holder's grace and its KILL, which comes a little after the grace.
readonly STOP_WATCH_SECONDS=$((STOP_GRACE_SECONDS + 2))

# Looks once a second, while the command runs or a TERM is being seen through, whether the holder is still there.
# HUP is ignored: it is what the kernel sends a suspended group whose holder was killed, and the watch must outlive it
# to stop the group. A `sleep` ended by the group's TERM is no failure.
watch_holder() {
  local command_pid=$$
  TERM_AT=''
  trap '' HUP
  trap note_term TERM
  while kill -0 "$command_pid" 2>/dev/null || [[ -n "$TERM_AT" ]]; do
    if [[ -n "$TERM_AT" ]]; then
      back_up_the_stop
    elif ! holder_is_running; then
      stop_own_group
    else
      sleep 1 || true
    fi
  done
}

# A TERM starts the grace anew only while the holder runs: it may be the holder's stop, whose grace must not be cut
# short. With the holder gone the grace keeps its start, so TERMs repeated inside the group (a member that answers
# TERM with a `kill 0`) cannot put the kill off for good; stop_own_group starts it when no TERM had.
note_term() {
  if holder_is_running; then
    TERM_AT=$SECONDS
  fi
}

# A holder that was killed may stay a zombie until its parent collects it; it is gone all the same.
holder_is_running() {
  local stat
  { read -r stat <"/proc/$HOLDER/stat"; } 2>/dev/null || return 1
  stat="${stat##*) }"
  [[ "${stat%% *}" != Z ]]
}

# Starts the stop the holder no longer can; back_up_the_stop ends it.
stop_own_group() {
  TERM_AT=$SECONDS
  kill -TERM 0 2>/dev/null || true
}

# After a TERM: ends the watch once it is the last of its group. A holder still running after its grace and its KILL
# did not stop the run: the watch goes back to watching it. The times count from the latest TERM that came while
# the holder ran (note_term may move it while this waits), or from the watch's own stop.
back_up_the_stop() {
  # A look at the group reads every process's stat, so the grace is timed by the clock, not by a count of looks.
  # SECONDS counts whole seconds, so this grace is 5 to 6 s: never shorter than the holder's. (EPOCHREALTIME is not
  # used: its decimal sign follows the locale.)
  while others_in_group && ((SECONDS <= TERM_AT + STOP_WATCH_SECONDS)); do
    kill_the_rest_without_holder
    sleep 0.1 || true
  done
  if ! others_in_group; then
    exit 0
  fi
  TERM_AT=''
}

# Kills the whole group, the watch with it, once the grace is over and no holder is left to.
kill_the_rest_without_holder() {
  if ((SECONDS > TERM_AT + STOP_GRACE_SECONDS)) && ! holder_is_running; then
    kill -KILL 0
  fi
}

# Whether a live process other than the watch is in the watch's process group.
others_in_group() {
  local self=$BASHPID group stat_file stat fields
  { read -r stat <"/proc/$self/stat"; } 2>/dev/null || return 1
  read -r _ _ group _ <<<"${stat##*) }"
  for stat_file in /proc/[0-9]*/stat; do
    { read -r stat <"$stat_file"; } 2>/dev/null || continue
    read -r -a fields <<<"${stat##*) }"
    if [[ "${fields[2]}" == "$group" && "${fields[0]}" != Z && "${stat%% *}" != "$self" ]]; then
      return 0
    fi
  done
  return 1
}

# Two forks, so the watch is no child of the command (a `wait` in it must not wait for the watch); no output, so it
# never holds the run's output open. TERM is ignored from before the fork until the watch has its trap, so a TERM in
# between cannot end the watch; the command gets TERM back at its default.
trap '' TERM
(watch_holder </dev/null >/dev/null 2>&1 &)
trap - TERM
# The run is not the terminal's foreground group: with TTOU and TTIN ignored, it writes to the terminal and changes
# its settings without being stopped (also under `stty tostop`), and a read from the terminal fails instead of
# waiting. `exec` takes the command as it is, also a path with `=` in it.
trap '' TTOU TTIN
exec "$@"
