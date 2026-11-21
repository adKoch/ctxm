# shellcheck shell=bash
# How the shell that holds a budget (budget.sh) answers the signals it gets while a run is in its own group.
# Sourced by budget.sh.

# A signal reaches only the holder (the run is another group). An ending signal stops the run, then ends the holder
# by the same signal; Ctrl-Z suspends the run with the holder. The traps look the run up when they fire: a signal
# before the run has started stops what there is, and the watch in the run's group stops the rest.
stop_run_when_signalled() {
  local signal
  for signal in "${ENDING_SIGNALS[@]}"; do
    # shellcheck disable=SC2064 # the signal is fixed now
    trap "end_by_signal $signal" "$signal"
  done
  trap suspend_with_run TSTP
}

# Ends the holder by the signal, so a caller sees what ended it; bash always ignores QUIT, which ends with its code.
end_by_signal() {
  stop_clock
  stop_run
  trap - "$1"
  kill -"$1" "$$"
  exit $((128 + $(kill -l "$1")))
}

# Stops the run, then the holder; when the holder is continued (fg, bg), continues the run.
suspend_with_run() {
  signal_run TSTP
  trap - TSTP
  kill -TSTP "$$"
  trap suspend_with_run TSTP
  signal_run CONT
}
