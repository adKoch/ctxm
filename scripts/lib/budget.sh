# shellcheck shell=bash
# The time budget of scripts/ (.claude/rules/nix.md rule 7; docs/scripts.md, "Time budgets"). Sourced by common.sh,
# and by budget-run.sh for its grace.
# A script takes its budget with one line after it entered the dev shell:
#   ensure_budget "$@"
# The shell that holds the budget (the holder) keeps the clock and starts the run in a process group of its own, so
# stopping the group stops everything the run started. The holder stops the run: over the budget, or when a signal
# ends the holder. A watch inside the group (budget-run.sh) stops it when the holder died without doing so, and
# finishes a stop the holder began.
# Nothing inside a budgeted run may leave that group: no `setsid`, no `set -m`, and `timeout` only with `--foreground`.

readonly BUDGET_VARIABLE=CTXM_BUDGET_SECONDS
readonly DEFAULT_BUDGET_SECONDS=300
# How long a stopped run gets to end by itself (TERM) before what is left of it is killed (KILL).
readonly STOP_GRACE_SECONDS=5
# What run_within_budget returns for a run it stopped over its budget; a command's own 124 comes back as 1.
readonly OVER_BUDGET=124
# How the clock (a `timeout`) ends when its time is up.
readonly CLOCK_TIMED_OUT=124
# The signals that end the holder; each stops the run first. Ctrl-Z (TSTP) suspends the run with the holder instead.
readonly ENDING_SIGNALS=(INT TERM HUP QUIT)
BUDGET_RUN="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/budget-run.sh"
readonly BUDGET_RUN

# Re-runs the calling script within its budget and ends with its result, unless a budget already covers this run
# (a script called by a budgeted script runs inside the caller's budget).
ensure_budget() {
  if [[ -n "${CTXM_WITHIN_BUDGET:-}" ]]; then
    return
  fi
  local seconds status=0
  seconds="$(budget_seconds "$BUDGET_VARIABLE" "$DEFAULT_BUDGET_SECONDS")"
  run_within_budget "$seconds" "$(script_path)" "$@" || status=$?
  if ((status == OVER_BUDGET)); then
    die "$(stop_message "$(shown_script_path)" "$seconds" "$BUDGET_VARIABLE")"
  fi
  exit "$status"
}

# Prints the budget the named variable sets, or the fallback when the variable is unset or empty.
budget_seconds() {
  local variable=$1 seconds="${!1:-$2}"
  [[ "$seconds" =~ ^[1-9][0-9]{0,4}$ ]] || die "$variable must be a whole number of seconds from 1 to 99999"
  printf '%s\n' "$seconds"
}

# Runs the command in a process group of its own, without input, and returns its status, or OVER_BUDGET when the
# budget ended first and the run was stopped. The holder's own traps for the signals it handles are back afterwards.
run_within_budget() {
  local seconds=$1 saved_traps status=0
  shift
  refuse_budget_inside_budget
  saved_traps="$(trap -p "${ENDING_SIGNALS[@]}" TSTP)"
  stop_run_when_signalled
  start_run "$seconds" "$@"
  finish_run || status=$?
  collect_run
  trap - "${ENDING_SIGNALS[@]}" TSTP
  eval "$saved_traps"
  return "$status"
}

# One budget at a time: an outer stop reaches only the holder of an inner run, and the outer report would come
# before the inner run has ended.
refuse_budget_inside_budget() {
  if [[ -n "${CTXM_WITHIN_BUDGET:-}" ]]; then
    die "$(shown_script_path) cannot run inside another script's budget; run it by itself"
  fi
}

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

# Starts the clock, then the run. The clock is a child of the holder that ends at the budget, or within a second
# once the holder is gone. It is a process group of its own, so the keys of the holder's terminal (Ctrl-C, Ctrl-\,
# Ctrl-Z) do not reach it. `timeout 0` sets no time: it only makes the run's process group, numbered by its PID.
# bash starts a background command with INT and QUIT ignored; `env` gives the run their defaults back (its command
# is `bash`, never the run's path, which `env` would take for an assignment if it held `=`). The run's first
# process, budget-run.sh, leaves the watch in the group and becomes the command.
start_run() {
  local seconds=$1
  shift
  timeout "$seconds" tail --pid="$$" -f /dev/null </dev/null >/dev/null 2>&1 &
  RUN_CLOCK=$!
  CTXM_WITHIN_BUDGET=1 timeout 0 env --default-signal=INT --default-signal=QUIT \
    bash "$BUDGET_RUN" "$$" "$@" </dev/null &
  RUN_GROUP=$!
}

# Waits for the run within its clock and returns the run's status (its own 124 as 1), after stopping the clock. When
# the clock ends first the run is stopped: at the budget the status is OVER_BUDGET; when the clock ended early (it
# was killed, or `tail` failed), it is 1, with a line saying so. A trap that returns (Ctrl-Z) breaks the wait off
# (status above 128, `ended` unset); the wait goes on.
finish_run() {
  local ended status
  while :; do
    status=0
    wait -n -p ended "$RUN_GROUP" "$RUN_CLOCK" 2>/dev/null || status=$?
    if [[ -n "${ended:-}" ]] || ((status <= 128)); then
      break
    fi
  done
  if [[ "${ended:-}" != "$RUN_CLOCK" ]]; then
    stop_clock
    return "$((status == OVER_BUDGET ? 1 : status))"
  fi
  stop_run
  if ((status != CLOCK_TIMED_OUT)); then
    printf 'error: the clock of the time budget ended early (status %s); the run was stopped\n' "$status" >&2
    return 1
  fi
  return "$OVER_BUDGET"
}

# Ends every process of the run's group: TERM first, then KILL for what is left when the grace is over.
stop_run() {
  local polls_left=$((STOP_GRACE_SECONDS * 10))
  signal_run TERM
  while run_has_members && ((polls_left > 0)); do
    sleep 0.1
    polls_left=$((polls_left - 1))
  done
  if run_has_members; then
    signal_run KILL
  fi
}

stop_clock() {
  if [[ -n "${RUN_CLOCK:-}" ]]; then
    kill -TERM "$RUN_CLOCK" 2>/dev/null || true
  fi
}

# Waits for the ended run and clock, so bash adds no job line ("Killed") to the output, and forgets them, so a later
# signal does not reach a group that is gone.
collect_run() {
  wait "$RUN_GROUP" "$RUN_CLOCK" 2>/dev/null || true
  unset RUN_GROUP RUN_CLOCK
}

signal_run() {
  if [[ -n "${RUN_GROUP:-}" ]]; then
    kill -"$1" -- "-$RUN_GROUP" 2>/dev/null || true
  fi
}

run_has_members() {
  [[ -n "${RUN_GROUP:-}" ]] && kill -0 -- "-$RUN_GROUP" 2>/dev/null
}

# The one line a budget stop prints (through `die`): what was stopped, its budget and where the budget came from.
stop_message() {
  local stopped=$1 seconds=$2 variable=$3
  printf '%s stopped: over its budget of %ss (%s)' "$stopped" "$seconds" "$(budget_origin "$variable")"
}

budget_origin() {
  if [[ -n "${!1:-}" ]]; then
    printf 'set by %s' "$1"
  else
    printf 'the default; %s sets it' "$1"
  fi
}
