# shellcheck shell=bash
# The first process of a budgeted run, started by run_within_budget (budget.sh) as the first member of the run's
# process group, with INT and QUIT at their defaults:
#   bash budget-run.sh <holder pid> <command> [argument ...]
# It leaves a watch in the group, then becomes the command. The watch backs the holder up:
# - a KILL of the holder, or a kill of the holder's process group, does not reach this group and leaves no holder to
#   stop it; the watch then stops the group itself;
# - when the group is told to end (TERM), the watch stays until the rest of it has ended and kills what is left after
#   the grace, so a holder that dies during the grace leaves nothing behind.
set -euo pipefail
# shellcheck source=budget.sh
source "$(dirname "${BASH_SOURCE[0]}")/budget.sh"
readonly HOLDER=$1
shift

# Looks once a second, while the command runs, whether the holder is still there. HUP is ignored: it is what the
# kernel sends a suspended group whose holder was killed, and the watch must outlive it to stop the group.
watch_holder() {
  local command_pid=$$
  trap '' HUP
  trap see_the_stop_through TERM
  while kill -0 "$command_pid" 2>/dev/null; do
    if ! holder_is_running; then
      stop_own_group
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

# Ends the group as the holder would: TERM, then KILL for what is left after the grace.
stop_own_group() {
  trap '' TERM
  kill -TERM 0 2>/dev/null || true
  see_the_stop_through
}

# Waits, up to the grace, until the watch is the last of its group, then ends; kills what is left after the grace.
see_the_stop_through() {
  local grace_ends=$((SECONDS + STOP_GRACE_SECONDS))
  trap '' TERM
  # A look at the group reads every process's stat, so the grace is timed by the clock, not by a count of looks.
  # SECONDS counts whole seconds, so this grace is 5 to 6 s: never shorter than the holder's. (EPOCHREALTIME is not
  # used: its decimal sign follows the locale.)
  while others_in_group && ((SECONDS <= grace_ends)); do
    sleep 0.1
  done
  if others_in_group; then
    kill -KILL 0
  fi
  exit 0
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
# never holds the run's output open.
(watch_holder </dev/null >/dev/null 2>&1 &)
# The run is not the terminal's foreground group: with TTOU and TTIN ignored, it writes to the terminal and changes
# its settings without being stopped (also under `stty tostop`), and a read from the terminal fails instead of
# waiting. `exec` takes the command as it is, also a path with `=` in it.
trap '' TTOU TTIN
exec "$@"
