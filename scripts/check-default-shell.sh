#!/usr/bin/env bash
# Fails when the default dev shell or the release (ctxm and its source archive) would pull what belongs in the audit
# or browser shell (REQ-012; wiki/pages/architecture/toolchain/shells.md): their packages by store name, or an advisory
# input of flake.lock, on any system; and when a named shell's CTXM_SHELL is not its own name (ensure_named_shell).
# Every advisory input of flake.lock is replaced by a stand-in folder while evaluating, twice, with two sets that
# differ in content and date: a checked output whose derivation differs between them uses an input (its path, hash or
# date), and a read of an advisory file while evaluating fails. Not seen: a use that changes no derivation (an input
# only forced, a `pathExists` with the same answer on both), and an input a file fetches by itself from the lock
# (`builtins.fetchTree`), which no stand-in replaces: it is fetched and the check passes. Short of that it fetches
# and builds nothing, also on a tree that breaks the rule; the store gets the stand-ins and derivations.
# Controls keep it from going blind: the audit shell must show every stand-in and its packages and differ between the
# sets, the browser shell its package. On success it prints each checked derivation: equal output before and after a
# flake change means none of them changed.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

readonly WORK_DIR="$CACHE_DIR/check-default-shell"
readonly STAND_INS="$WORK_DIR/stand-ins"
readonly NIX_LOG="$WORK_DIR/nix.log"
readonly CLOSURE="$WORK_DIR/closure"
# The store names of the packages the audit and browser shells add; `cargo-auditable` is a different package.
readonly AUDIT_PACKAGES=(cargo-audit osv-scanner npm-advisories)
readonly BROWSER_PACKAGES=(chromium)
# Per system, Nix functions printing each output with its role and its derivation, or for a named shell (every one
# but `default`) its CTXM_SHELL. The `${…}` are Nix's.
# shellcheck disable=SC2016
readonly SHELL_ROLES='system: shells: "audit devShells.${system}.audit ${shells.audit.drvPath}
browser devShells.${system}.browser ${shells.browser.drvPath}
checked devShells.${system}.default ${shells.default.drvPath}
" + builtins.concatStringsSep "" (map (name: "named devShells.${system}.${name} ${shells.${name}.CTXM_SHELL or "none"}
") (builtins.filter (name: name != "default") (builtins.attrNames shells)))'
# shellcheck disable=SC2016
readonly PACKAGE_ROLES='system: packages: "checked packages.${system}.ctxm ${packages.ctxm.drvPath}
checked packages.${system}.release-source ${packages.release-source.drvPath}
"'
problems=0

main() {
  mkdir -p "$WORK_DIR"
  rm -rf "$STAND_INS"
  list_advisory_inputs >"$WORK_DIR/inputs"
  make_stand_ins first 86400
  make_stand_ins second 172800
  list_derivations first >"$WORK_DIR/derivations-first"
  list_derivations second >"$WORK_DIR/derivations-second"
  require_stand_ins_placed first
  compare_stand_in_sets >"$WORK_DIR/changed"
  check_each_derivation <"$WORK_DIR/derivations-first"
  ((problems == 0)) || die "$problems output(s) pull the audit's or the browser's downloads; keep them in their shells"
}

# The advisory inputs of flake.lock by name; a name becomes a folder, so it is checked first.
list_advisory_inputs() {
  local names name
  names="$(advisory_input_names)"
  [[ -n "$names" ]] || die "flake.lock has no advisories-* input; update this check with the flake"
  for name in $names; do
    [[ "$name" =~ ^advisories-[A-Za-z0-9_-]+$ ]] || die "flake.lock has an advisory input with an unusual name"
    printf '%s\n' "$name"
  done
}

advisory_input_names() {
  node -e '
    const nodes = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8")).nodes;
    for (const name of Object.keys(nodes)) if (name.startsWith("advisories-")) console.log(name);
  ' "$REPO_ROOT/flake.lock"
}

# One stand-in folder per input for the set: a file with the input's and the set's names, dated at the given second,
# so each stand-in has its own content, store path and date. Its `--override-input` arguments go to a file.
make_stand_ins() {
  local set=$1 seconds=$2 name folder
  : >"$WORK_DIR/overrides-$set"
  while read -r name; do
    folder="$STAND_INS/$set/$name"
    mkdir -p "$folder"
    printf '%s %s\n' "$name" "$set" >"$folder/replaced-input"
    touch -d "@$seconds" "$folder/replaced-input" "$folder"
    printf '%s\n' --override-input "$name" "path:$folder" >>"$WORK_DIR/overrides-$set"
  done <"$WORK_DIR/inputs"
}

# Prints `<role> <output> <derivation or name>` for every system, with the set's stand-ins. Nix notes every replaced
# input on stderr; they go to the log, which a failure points to.
list_derivations() {
  local set=$1 overrides
  mapfile -t overrides <"$WORK_DIR/overrides-$set"
  evaluate devShells "$SHELL_ROLES" "${overrides[@]}"
  evaluate packages "$PACKAGE_ROLES" "${overrides[@]}"
}

evaluate() {
  local output=$1 roles=$2
  shift 2
  nix eval --raw "$@" "$REPO_ROOT#$output" 2>"$NIX_LOG" \
    --apply "outputs: builtins.concatStringsSep \"\" (builtins.attrValues (builtins.mapAttrs ($roles) outputs))" \
    || die "evaluating $output failed: an advisory file read, or flake.nix or nix/ (${NIX_LOG#"$REPO_ROOT"/})"
}

# The evaluation copied each stand-in into the store; it must be where this check computes it, or the closures
# cannot show it.
require_stand_ins_placed() {
  local name path
  while read -r name; do
    path="$(stand_in_path "$STAND_INS/$1/$name")"
    [[ -d "$path" ]] || die "the host's Nix stored the stand-in of $name elsewhere than computed ($path)"
    printf '%s\n' "$path"
  done <"$WORK_DIR/inputs" >"$WORK_DIR/stand-in-paths"
}

# Where Nix puts a path input with the folder's content.
stand_in_path() {
  local hash
  hash="$(nix hash path "$1")"
  nix-store --print-fixed-path --recursive sha256 "$hash" source
}

check_each_derivation() {
  local role output derivation
  while read -r role output derivation; do
    case "$role" in
      audit) require_audit_control "$output" "$derivation" ;;
      browser) write_closure "$output" "$derivation" && require_seen "$output" "${BROWSER_PACKAGES[@]}" ;;
      named) require_own_name "$output" "$derivation" ;;
      *) require_kept_out "$output" "$derivation" ;;
    esac
  done
}

# The derivation closure: the derivation itself, every derivation it needs and their sources.
write_closure() {
  nix-store --query --requisites "$2" >"$CLOSURE"
  grep -qFx "$2" "$CLOSURE" || die "the closure of $1 could not be read"
}

require_audit_control() {
  local path
  write_closure "$1" "$2"
  require_seen "$1" "${AUDIT_PACKAGES[@]}"
  while read -r path; do
    grep -qFx "$path" "$CLOSURE" || die "$1 shows no advisory input (stand-in $path); update this check with the flake"
  done <"$WORK_DIR/stand-in-paths"
}

# A control: the closure must show each named package, or the check would not see it either.
require_seen() {
  local output=$1 name
  shift
  for name in "$@"; do
    grep -qE "$(name_pattern "$name")" "$CLOSURE" || die "$output shows no $name; update this check with the flake"
  done
}

# A matcher for store paths of the named packages, with or without a version or an output after the name.
name_pattern() {
  local IFS='|'
  printf '/[0-9a-z]{32}-(%s)([-.]|$)' "$*"
}

# ensure_named_shell enters a shell until CTXM_SHELL names it: a shell that names itself otherwise is never entered.
require_own_name() {
  [[ "$2" == "${1##*.}" ]] || die "$1 sets CTXM_SHELL to $2, not to its own name; set CTXM_SHELL = \"${1##*.}\""
}

require_kept_out() {
  local found
  write_closure "$1" "$2"
  found="$(grep -E "$(name_pattern "${AUDIT_PACKAGES[@]}" "${BROWSER_PACKAGES[@]}")" "$CLOSURE"
    grep -Fx -f "$WORK_DIR/stand-in-paths" "$CLOSURE"
    grep -qFx "$1" "$WORK_DIR/changed" && echo "a derivation that changes with the advisory inputs")" \
    || true
  if [[ -n "$found" ]]; then
    report_pulled "$1" "$found"
  else
    printf '%s ok %s\n' "$1" "$2"
  fi
}

# Prints each checked output whose derivation changes with the stand-ins; the audit shell must change (the control
# that the sets differ).
compare_stand_in_sets() {
  local role output first second
  while read -r role output first <&3 && read -r _ _ second <&4; do
    if [[ "$role" == checked && "$first" != "$second" ]]; then
      printf '%s\n' "$output"
    elif [[ "$role" == audit && "$first" == "$second" ]]; then
      die "$output is the same with either set of stand-ins; this check no longer sees the inputs' use"
    fi
  done 3<"$WORK_DIR/derivations-first" 4<"$WORK_DIR/derivations-second"
}

report_pulled() {
  printf '%s pulls:\n%s\n' "$1" "$2" >&2
  problems=$((problems + 1))
}

main "$@"
