# shellcheck shell=bash
# The process group of a budgeted run (budget.sh), as its holder signals and stops it. Sourced by budget.sh; used by
# the end of a run there and by the holder's traps (budget-signals.sh).

# Ends every process of the run's group: TERM first, then KILL for what is left when the grace is over. A key of the
# terminal pressed meanwhile (Ctrl-C again) kills the holder's `sleep`, and bash runs the holder's trap for it inside
# this stop: that trap stops the run anew, with a grace of its own, and ends the holder. A `sleep` ended in any other
# way is no failure: the stop goes on.
stop_run() {
  signal_run TERM
  wait_while_run_has_members "$STOP_GRACE_SECONDS"
  if run_has_members; then
    signal_run KILL
    wait_while_run_has_members "$STOP_KILL_WAIT_SECONDS"
  fi
}

# Looks every tenth of a second, for at most the given seconds, whether the run still has members. A KILL cannot be
# refused, so a run still there after the wait is one the kernel is still ending.
# Usage: wait_while_run_has_members <seconds>
wait_while_run_has_members() {
  local polls_left=$(($1 * 10))
  while run_has_members && ((polls_left > 0)); do
    sleep 0.1 || true
    polls_left=$((polls_left - 1))
  done
}

# Signals the run's group, once it is there: a signal that comes as the run starts would otherwise find no group and
# be lost, and the run would start after its stop. A first process that stopped before it made its group (a Ctrl-Z in
# that window, the holder continued alone later) has none, and is signalled by its number.
signal_run() {
  if [[ -n "${RUN_GROUP:-}" ]]; then
    wait_for_run_group
    kill -"$1" -- "-$RUN_GROUP" 2>/dev/null || kill -"$1" -- "$RUN_GROUP" 2>/dev/null || true
  fi
}

# Waits until the run's first process leads a group of its own (`timeout 0` makes it as it starts), has ended, or is
# stopped. Until then that process is in the holder's group, and a signal to the run's group reaches nothing. A
# Ctrl-Z in that window stops it there with the holder (the terminal's foreground job); it makes no group while
# stopped, and the continue of the holder's job continues it too, so it is not waited for.
wait_for_run_group() {
  local stat state group
  while { read -r stat <"/proc/$RUN_GROUP/stat"; } 2>/dev/null; do
    read -r state _ group _ <<<"${stat##*) }"
    if [[ "$state" == [ZT] || "$group" == "$RUN_GROUP" ]]; then
      return
    fi
    sleep 0.01 || true
  done
}

# True while the run's group has a member, or its first process, which has no group while it is stopped in the holder's.
run_has_members() {
  [[ -n "${RUN_GROUP:-}" ]] && { kill -0 -- "-$RUN_GROUP" 2>/dev/null || kill -0 -- "$RUN_GROUP" 2>/dev/null; }
}
