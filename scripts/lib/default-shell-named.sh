# shellcheck shell=bash
# What a named shell must say of itself, judged by scripts/check-default-shell.sh (via default-shell-closures.sh, which
# sources this file): its name and the hash of the flake's files. Uses `quoted` and print_flake_hash (common.sh).

# ensure_named_shell enters a shell once and refuses it when CTXM_SHELL does not name it: a shell that names itself
# otherwise, or names nothing, is refused at its first use.
require_own_name() {
  local expected=${1##*.}
  [[ -n "$2" && "$2" == "$expected" ]] \
    || die "$(quoted "$1") sets CTXM_SHELL to $(quoted "$2"), not to its own name;" \
      "set CTXM_SHELL = \"$(quoted "$expected")\""
}

# ensure_named_shell refuses a shell whose CTXM_FLAKE_HASH is not print_flake_hash once it entered it, so a hashed file
# set that one side reads and the other does not would refuse every named-shell script at its first use.
require_own_flake_hash() {
  local expected
  expected="$(print_flake_hash)"
  [[ "$2" == "$expected" ]] \
    || die "$(quoted "$1") sets CTXM_FLAKE_HASH to $(quoted "$2"), not what print_flake_hash (scripts/lib/common.sh)" \
      "gives, $expected: the two read other files; change nix/named-shells.nix and print_flake_hash together"
}
