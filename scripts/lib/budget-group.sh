# shellcheck shell=bash
# The process group of a budgeted run (budget.sh), as its holder signals and stops it. Sourced by budget.sh; used by
# the end of a run there and by the holder's traps (budget-signals.sh).

# Ends every process of the run's group: TERM first, then KILL for what is left when the grace is over. A `sleep`
# ended by a key of the holder's terminal is no failure: the stop goes on.
stop_run() {
  local polls_left=$((STOP_GRACE_SECONDS * 10))
  signal_run TERM
  while run_has_members && ((polls_left > 0)); do
    sleep 0.1 || true
    polls_left=$((polls_left - 1))
  done
  if run_has_members; then
    signal_run KILL
  fi
}

# Signals the run's group, once it is there: a signal that comes as the run starts would otherwise find no group and
# be lost, and the run would start after its stop.
signal_run() {
  if [[ -n "${RUN_GROUP:-}" ]]; then
    wait_for_run_group
    kill -"$1" -- "-$RUN_GROUP" 2>/dev/null || true
  fi
}

# Waits until the run's first process leads a group of its own (`timeout 0` makes it as it starts) or has ended.
# Until then that process is in the holder's group, and a signal to the run's group reaches nothing.
wait_for_run_group() {
  local stat state group
  while { read -r stat <"/proc/$RUN_GROUP/stat"; } 2>/dev/null; do
    read -r state _ group _ <<<"${stat##*) }"
    if [[ "$state" == Z || "$group" == "$RUN_GROUP" ]]; then
      return
    fi
    sleep 0.01 || true
  done
}

run_has_members() {
  [[ -n "${RUN_GROUP:-}" ]] && kill -0 -- "-$RUN_GROUP" 2>/dev/null
}
