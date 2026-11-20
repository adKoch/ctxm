# shellcheck shell=bash
# The time budget of scripts/ (.claude/rules/nix.md rule 7; docs/scripts.md, "Time budgets"). Sourced by common.sh.
# A script takes its budget with one line after it entered the dev shell:
#   ensure_budget "$@"
# A budgeted run is a process group of its own (coreutils `timeout` makes it), so stopping the group stops everything
# the run started. Nothing inside a budgeted run may leave that group: no `setsid`, and `timeout` only with
# `--foreground`.

readonly BUDGET_VARIABLE=CTXM_BUDGET_SECONDS
readonly DEFAULT_BUDGET_SECONDS=300
# How long a stopped run gets to end by itself (TERM) before what is left of it is killed (KILL).
readonly STOP_GRACE_SECONDS=5
# What run_within_budget returns for a run it stopped. It is also what `timeout` ends with after stopping its
# command; TIMEOUT_KILLED is how it ends when the command ignored TERM and it killed the group, itself included.
readonly OVER_BUDGET=124
readonly TIMEOUT_KILLED=137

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
    die "$(stop_message "scripts/$(basename "$0")" "$seconds" "$BUDGET_VARIABLE")"
  fi
  exit "$status"
}

# Prints the budget the named variable sets, or the fallback when the variable is unset or empty.
budget_seconds() {
  local variable=$1 seconds="${!1:-$2}"
  [[ "$seconds" =~ ^[1-9][0-9]{0,4}$ ]] || die "$variable must be a whole number of seconds from 1 to 99999"
  printf '%s\n' "$seconds"
}

# Runs the command in a process group of its own, without input, and returns its status. A command still running
# when the budget ends is stopped with its whole group and the status is OVER_BUDGET; a command that ends with
# that number by itself is a plain failure (1).
run_within_budget() {
  local seconds=$1 started=$SECONDS status=0 group
  shift
  # bash starts a background command with INT and QUIT ignored; `env` gives the run their defaults back.
  CTXM_WITHIN_BUDGET=1 timeout --kill-after="$STOP_GRACE_SECONDS" "$seconds" \
    env --default-signal=INT --default-signal=QUIT "$@" </dev/null &
  group=$!
  stop_group_when_signalled "$group"
  # `timeout` is in the group it kills; bash would add a "Killed" job line to the stop line.
  wait "$group" 2>/dev/null || status=$?
  trap - INT TERM HUP
  if ((SECONDS - started >= seconds)) && timeout_stopped_command "$status"; then
    stop_group "$group"
    return "$OVER_BUDGET"
  fi
  return "$((status == OVER_BUDGET ? 1 : status))"
}

# An interrupt reaches only this shell, never the group: stop the group, then end by the same signal as before.
stop_group_when_signalled() {
  local group=$1 signal
  for signal in INT TERM HUP; do
    # shellcheck disable=SC2064 # the group and the signal are fixed now, not when the trap runs
    trap "stop_group $group; trap - $signal; kill -$signal \$\$" "$signal"
  done
}

timeout_stopped_command() {
  (($1 == OVER_BUDGET || $1 == TIMEOUT_KILLED))
}

# Ends every process of the group: TERM first, then KILL for what is left when the grace is over.
stop_group() {
  local group=$1 polls_left=$((STOP_GRACE_SECONDS * 10))
  kill -TERM -- "-$group" 2>/dev/null || return 0
  # `timeout` ends when its command has; until it is collected here it would count as a member.
  wait "$group" 2>/dev/null || true
  while group_has_members "$group" && ((polls_left > 0)); do
    sleep 0.1
    polls_left=$((polls_left - 1))
  done
  kill -KILL -- "-$group" 2>/dev/null || true
}

group_has_members() {
  kill -0 -- "-$1" 2>/dev/null
}

# The one line a budget stop prints (through `die`): what was stopped, its budget and the variable that sets it.
stop_message() {
  local stopped=$1 seconds=$2 variable=$3
  printf '%s stopped: over its budget of %ss (set by %s)' "$stopped" "$seconds" "$variable"
}
