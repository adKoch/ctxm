#!/usr/bin/env bash
# Runs the minimal tier (CLAUDE.md, Verification) within its time budget (.claude/rules/nix.md rule 7): build, lint,
# unit tests (Rust and web UI), wiki check, API contract check, third-party notices check, hidden-characters check,
# default-shell check.
# Each step's log goes to .cache/check/<step>.log; the summary lists each step's result, its time and the time it was
# allowed. A step is allowed its own budget (CTXM_STEP_BUDGET_SECONDS, default: the run's) or what is left of the
# run's (CTXM_BUDGET_SECONDS), whichever is less; the run ends at the step that uses up the run's budget.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
refuse_budget_inside_budget

readonly LOG_DIR="$CACHE_DIR/check"
readonly STEPS=(build lint test check-wiki check-api check-notices check-hidden-characters check-default-shell)
readonly STEP_BUDGET_VARIABLE=CTXM_STEP_BUDGET_SECONDS
RUN_BUDGET="$(budget_seconds "$BUDGET_VARIABLE" "$DEFAULT_BUDGET_SECONDS")"
STEP_BUDGET="$(budget_seconds "$STEP_BUDGET_VARIABLE" "$RUN_BUDGET")"
readonly RUN_BUDGET STEP_BUDGET
failed=0

run_step() {
  local step=$1 allowed started=$SECONDS status
  allowed="$(seconds_allowed)"
  if ((allowed <= 0)); then
    print_step "$step" 'not run'
    end_run_over_budget
  fi
  # Only the step's output goes to its log; a line of the budget's own (a clock that ended early) comes on stderr.
  # A plain command, so a failure inside it ends this script (budget.sh, run_within_budget).
  # shellcheck disable=SC2016 # the inner shell expands them
  run_within_budget "$allowed" bash -c 'exec "$0" >"$1" 2>&1' "$REPO_ROOT/scripts/$step.sh" "$LOG_DIR/$step.log"
  status=$RUN_STATUS
  print_step_result "$step" "$status" "$((SECONDS - started))s of ${allowed}s"
  ((status == 0)) || failed=$((failed + 1))
  if ((status == OVER_BUDGET)); then
    ((SECONDS < RUN_BUDGET)) || end_run_over_budget
    print_step_stop_line "$step"
  fi
}

# SECONDS counts from the start of this shell, so it is the time the run has used. A step never gets more than the
# run has left, so the run's budget needs no watch of its own.
seconds_allowed() {
  local left=$((RUN_BUDGET - SECONDS))
  printf '%s\n' "$((left < STEP_BUDGET ? left : STEP_BUDGET))"
}

print_step_result() {
  local step=$1 status=$2 timing=$3 log="${LOG_DIR#"$REPO_ROOT"/}/$1.log"
  case "$status" in
    0) print_step "$step" ok "$timing" ;;
    "$OVER_BUDGET") print_step "$step" STOPPED "$timing ($log)" ;;
    *) print_step "$step" FAILED "$timing ($log)" ;;
  esac
}

print_step() {
  printf '%-*s %-8s %s\n' "$STEP_NAME_WIDTH" "$@"
}

# The summary's first column is as wide as the longest step name, and at least as wide as `total`.
longest_step_name() {
  local step width=${#STEPS[0]}
  for step in "${STEPS[@]}" total; do
    if ((${#step} > width)); then width=${#step}; fi
  done
  printf '%s\n' "$width"
}

# A step stopped over its own budget is a failed step; the run goes on.
print_step_stop_line() {
  printf 'error: %s\n' "$(stop_message "step $1" "$STEP_BUDGET" "$STEP_BUDGET_VARIABLE")" >&2
}

end_run_over_budget() {
  die "$(stop_message "$(shown_script_path)" "$RUN_BUDGET" "$BUDGET_VARIABLE")"
}

STEP_NAME_WIDTH="$(longest_step_name)"
readonly STEP_NAME_WIDTH
mkdir -p "$LOG_DIR"
for step in "${STEPS[@]}"; do run_step "$step"; done
print_step total '' "${SECONDS}s of ${RUN_BUDGET}s"
((failed == 0)) || die "$failed step(s) failed"
