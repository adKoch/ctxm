# shellcheck shell=bash
# The judging half of scripts/check-default-shell.sh: what each checked output's closure may hold, the controls that
# keep the check from going blind, and the variables that must be store paths. Sourced after common.sh, with
# WORK_DIR and CLOSURE set and `problems` counting the outputs that pull what they must not.

# The store names of the packages the audit and browser shells add; `cargo-auditable` is a different package.
readonly AUDIT_PACKAGES=(cargo-audit osv-scanner npm-advisories)
readonly BROWSER_PACKAGES=(chromium)

# Reads the lines `<role> <output> <derivation, name or value>` of the first set on standard input.
check_each_derivation() {
  local role output derivation
  while read -r role output derivation; do
    case "$role" in
      audit) require_audit_control "$output" "$derivation" ;;
      browser) write_closure "$output" "$derivation" && require_seen "$output" "${BROWSER_PACKAGES[@]}" ;;
      named) require_own_name "$output" "$derivation" ;;
      variable) require_store_path "$output" "$derivation" ;;
      checked) require_kept_out "$output" "$derivation" ;;
      *) die "the evaluation gave a line of an unknown kind ($(quoted "$role")); update this check with the flake" ;;
    esac
  done
}

# Prints the text escaped, so a value or an output name from the flake never reaches a message as it is. Store paths
# from Nix are printed as they are: the store allows no character that needs escaping in their names.
quoted() {
  printf '%q' "$1"
}

# grep, with a status above 1 (an error: a missing or unreadable file, a bad pattern) ending the script; no match is
# status 1, which the caller reads.
grep_matches() {
  local status=0
  grep "$@" || status=$?
  ((status < 2)) || die "grep failed (status $status) on the closure or a list beside it (${WORK_DIR#"$REPO_ROOT"/})"
  return "$status"
}

# The derivation closure: the derivation itself, every derivation it needs and their sources.
write_closure() {
  nix-store --query --requisites "$2" >"$CLOSURE"
  grep_matches -qFx "$2" "$CLOSURE" || die "the closure of $(quoted "$1") could not be read"
}

require_audit_control() {
  local path
  write_closure "$1" "$2"
  require_seen "$1" "${AUDIT_PACKAGES[@]}"
  while read -r path; do
    grep_matches -qFx "$path" "$CLOSURE" \
      || die "$(quoted "$1") shows no advisory input (stand-in $path); update this check with the flake"
  done <"$WORK_DIR/stand-in-paths"
}

# A control: the closure must show each named package, or the check would not see it either.
require_seen() {
  local output=$1 name
  shift
  for name in "$@"; do
    grep_matches -qE "$(name_pattern "$name")" "$CLOSURE" \
      || die "$(quoted "$output") shows no $name; update this check with the flake"
  done
}

# A matcher for store paths of the named packages, with or without a version or an output after the name.
name_pattern() {
  local IFS='|'
  printf '/[0-9a-z]{32}-(%s)([-.]|$)' "$*"
}

# ensure_named_shell enters a shell once and refuses it when CTXM_SHELL does not name it: a shell that names itself
# otherwise, or names nothing, is refused at its first use.
require_own_name() {
  local expected=${1##*.}
  [[ -n "$2" && "$2" == "$expected" ]] \
    || die "$(quoted "$1") sets CTXM_SHELL to $(quoted "$2"), not to its own name;" \
      "set CTXM_SHELL = \"$(quoted "$expected")\""
}

# A program the shells name by path must be that program of the package, in the store: a path from anywhere else
# would run whatever is there. The pattern is taken apart from the match: a failure inside the match's `$(...)` would
# leave an empty pattern, which matches every value.
require_store_path() {
  local variable=${1##*.} pattern
  pattern="$(store_path_pattern "$variable")" || refuse_unknown_variable "$variable"
  [[ "$2" =~ $pattern ]] \
    || die "$(quoted "$1") is $(quoted "$2"), not a store path of the program $variable names; set it with getExe"
}

# Usage: store_path_pattern <variable>; fails for a variable it does not know. util-linux's `script` and `setpriv`
# come from util-linuxMinimal.
store_path_pattern() {
  local program=${1#CTXM_}
  program=${program,,}
  case "$1" in
    CTXM_SCRIPT | CTXM_SETPRIV) printf '^/nix/store/[0-9a-z]{32}-util-linux-minimal-[^/]+-bin/bin/%s$' "$program" ;;
    CTXM_CHROMIUM) printf '^/nix/store/[0-9a-z]{32}-chromium-[^/]+/bin/chromium$' ;;
    *) return 1 ;;
  esac
}

refuse_unknown_variable() {
  die "this check does not know the variable $(quoted "$1"); give it a store path pattern with the flake"
}

require_kept_out() {
  local found
  write_closure "$1" "$2"
  found="$(list_pulled "$1")"
  if [[ -n "$found" ]]; then
    report_pulled "$1" "$found"
  else
    printf '%s ok %s\n' "$(quoted "$1")" "$2"
  fi
}

# Prints what the output's closure holds that it must not: a package of the audit or browser shell, a stand-in or an
# input at its locked path, and a derivation that changes with the advisory inputs.
list_pulled() {
  grep_matches -E "$(name_pattern "${AUDIT_PACKAGES[@]}" "${BROWSER_PACKAGES[@]}")" "$CLOSURE" || true
  grep_matches -Fx -f "$WORK_DIR/stand-in-paths" "$CLOSURE" || true
  grep_matches -Fx -f "$WORK_DIR/locked-paths" "$CLOSURE" || true
  if grep_matches -qFx "$1" "$WORK_DIR/changed"; then
    echo "a derivation that changes with the advisory inputs"
  fi
}

# Prints each checked output whose derivation differs between the first set and the other; the audit shell must
# differ (the control that the sets differ, and for the dated set that the stand-ins' date is seen). Outputs are
# paired by role and name.
# Usage: compare_stand_in_sets <other set> <what the audit shell's sameness means>
compare_stand_in_sets() {
  local role output first key meaning=$2
  local -A others=() paired=()
  read_derivations others "$WORK_DIR/derivations-$1"
  while read -r role output first; do
    key="$role $output"
    [[ -n "${others[$key]+set}" ]] || refuse_unpaired "$output"
    paired[$key]=1
    if [[ "$role" == checked && "$first" != "${others[$key]}" ]]; then
      printf '%s\n' "$output"
    elif [[ "$role" == audit && "$first" == "${others[$key]}" ]]; then
      die "$(quoted "$output") is the same with either set of stand-ins; $meaning"
    fi
  done <"$WORK_DIR/derivations-first"
  for key in "${!others[@]}"; do
    [[ -n "${paired[$key]+set}" ]] || refuse_unpaired "${key#* }"
  done
}

# Fills the named array with each line's derivation (or value), keyed by its role and output. The keys are read with
# `${array[$key]+set}`, never `[[ -v array[...] ]]`, which would expand a key a second time.
# Usage: read_derivations <array name> <file>
read_derivations() {
  local -n derivations=$1
  local role output derivation
  while read -r role output derivation; do
    # shellcheck disable=SC2034 # a name reference: the caller reads the array it fills
    derivations["$role $output"]=$derivation
  done <"$2"
}

refuse_unpaired() {
  die "$(quoted "$1") is in one evaluation and not in the other"
}

report_pulled() {
  printf '%s pulls:\n%s\n' "$(quoted "$1")" "$2" >&2
  problems=$((problems + 1))
}
