# shellcheck shell=bash
# What a named shell must say of itself, judged by scripts/check-default-shell.sh (via default-shell-closures.sh, which
# sources this file): its name and the hash of the flake's files, and a control that both are judged for every named
# shell. Uses `quoted`, read_derivations (default-shell-closures.sh) and print_flake_hash (common.sh).

# ensure_named_shell enters a shell once and refuses it when CTXM_SHELL does not name it: a shell that names itself
# otherwise, or names nothing, is refused at its first use.
require_own_name() {
  local expected=${1##*.}
  [[ -n "$2" && "$2" == "$expected" ]] \
    || die "$(quoted "$1") sets CTXM_SHELL to $(quoted "$2"), not to its own name;" \
      "set CTXM_SHELL = \"$(quoted "$expected")\""
}

# ensure_named_shell refuses a shell whose CTXM_FLAKE_HASH is not print_flake_hash once it entered it, so a hashed file
# set that one side reads and the other does not would refuse every named-shell script at its first use. The likeliest
# cause is a new nix/ file git does not track: print_flake_hash reads it, Nix does not see it.
require_own_flake_hash() {
  local expected
  expected="$(print_flake_hash)"
  [[ "$2" == "$expected" ]] \
    || die "$(quoted "$1") sets CTXM_FLAKE_HASH to $(quoted "$2"), not what print_flake_hash (scripts/lib/common.sh)" \
      "gives, $expected: the two read other files; \`git add\` a new nix/ file, or change nix/named-shells.nix and" \
      "print_flake_hash together"
}

# A control: every named shell has both a `named` and a `flakehash` line, so a role dropped from SHELL_ROLES
# (default-shell-evaluate.sh) fails here instead of leaving its judgement unrun. The audit and browser shells are
# named shells.
# Usage: require_named_shells_judged <derivations file>
require_named_shells_judged() {
  local -A evaluated=()
  local key role output
  read_derivations evaluated "$1"
  for key in "${!evaluated[@]}"; do
    read -r role output <<<"$key"
    case "$role" in
      audit | browser | named | flakehash) require_judged_by_both evaluated "$output" ;;
    esac
  done
}

# Usage: require_judged_by_both <array name> <output>
require_judged_by_both() {
  local -n lines_of=$1
  local role
  for role in named flakehash; do
    [[ -n "${lines_of["$role $2"]+set}" ]] \
      || die "$(quoted "$2") has no $role line in the evaluation; update this check with the flake"
  done
}
