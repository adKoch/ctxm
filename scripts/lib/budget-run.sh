# shellcheck shell=bash
# The first process of a budgeted run, started by run_within_budget (budget.sh) as the first member of the run's
# process group:
#   bash budget-run.sh <holder pid> <command> [argument ...]
# It leaves a watch in the group, then becomes the command. A KILL of the holder, or a kill of the holder's process
# group, does not reach this group and leaves no holder to stop it; the watch then stops the group itself.
set -euo pipefail
# shellcheck source=budget.sh
source "$(dirname "${BASH_SOURCE[0]}")/budget.sh"
readonly HOLDER=$1
shift

# Looks once a second, while the command runs, whether the holder is still there.
watch_holder() {
  local command_pid=$$
  while kill -0 "$command_pid" 2>/dev/null; do
    if ! holder_is_running; then
      stop_own_group
      return
    fi
    sleep 1
  done
}

# A holder that was killed may stay a zombie until its parent collects it; it is gone all the same.
holder_is_running() {
  local stat
  { read -r stat <"/proc/$HOLDER/stat"; } 2>/dev/null || return 1
  stat="${stat##*) }"
  [[ "${stat%% *}" != Z ]]
}

# Ends the group as the holder would (TERM, then KILL after the grace). The watch is a member, so it outlasts the
# TERM and ends with the KILL.
stop_own_group() {
  trap '' TERM
  kill -TERM 0 2>/dev/null || true
  sleep "$STOP_GRACE_SECONDS"
  kill -KILL 0
}

# Two forks, so the watch is no child of the command (a `wait` in it must not wait for the watch); no output, so it
# never holds the run's output open.
(watch_holder </dev/null >/dev/null 2>&1 &)
# bash starts a background command with INT and QUIT ignored; the run gets their defaults back. The run is not the
# terminal's foreground group: with TTOU and TTIN ignored, it writes to the terminal and changes its settings
# without being stopped (also under `stty tostop`), and a read from the terminal fails instead of waiting.
exec env --default-signal=INT --default-signal=QUIT --ignore-signal=TTOU --ignore-signal=TTIN "$@"
