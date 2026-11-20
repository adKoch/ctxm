#!/usr/bin/env bash
# Fails when the default dev shell or what is released (ctxm and its source archive) would pull what belongs in the
# audit or browser shell (REQ-012; wiki/pages/architecture/toolchain/shells.md): one of those shells' packages, by its
# store name, or an advisory input of flake.lock, on every system the flake has.
# Every advisory input is replaced by a stand-in folder while evaluating, so the check fetches no advisory data, also
# on a tree that breaks the rule: a use of an input shows as its stand-in in a closure, and a read of an advisory file
# while evaluating fails. A read that only tests for a file (`pathExists`, `readDir`) is not seen. It reads
# derivations only and builds nothing. Its controls keep it from going blind: the audit shell must show every
# stand-in and its packages, the browser shell its package. On success it prints each checked derivation: equal
# output before and after a flake change means none of them changed.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

readonly WORK_DIR="$CACHE_DIR/check-default-shell"
readonly STAND_INS="$WORK_DIR/stand-ins"
readonly STAND_IN_PATHS="$WORK_DIR/stand-in-paths"
readonly NIX_LOG="$WORK_DIR/nix.log"
readonly CLOSURE="$WORK_DIR/closure"
# The store names of the packages the audit and browser shells add; `cargo-auditable` is a different package.
readonly AUDIT_PACKAGES=(cargo-audit osv-scanner npm-advisories)
readonly BROWSER_PACKAGES=(chromium)
# Per system, Nix functions printing each output with its role (a control, audit or browser, or checked) and its
# derivation. The `${…}` are Nix's.
# shellcheck disable=SC2016
readonly SHELL_ROLES='system: shells: "audit devShells.${system}.audit ${shells.audit.drvPath}
browser devShells.${system}.browser ${shells.browser.drvPath}
checked devShells.${system}.default ${shells.default.drvPath}
"'
# shellcheck disable=SC2016
readonly PACKAGE_ROLES='system: packages: "checked packages.${system}.ctxm ${packages.ctxm.drvPath}
checked packages.${system}.release-source ${packages.release-source.drvPath}
"'
OVERRIDES=()
problems=0

main() {
  local role output derivation
  replace_advisory_inputs
  list_derivations devShells "$SHELL_ROLES" >"$WORK_DIR/derivations"
  list_derivations packages "$PACKAGE_ROLES" >>"$WORK_DIR/derivations"
  while read -r role output derivation; do
    write_closure "$output" "$derivation"
    case "$role" in
      audit) require_seen "$output" "${AUDIT_PACKAGES[@]}" && require_inputs_seen "$output" ;;
      browser) require_seen "$output" "${BROWSER_PACKAGES[@]}" ;;
      *) require_kept_out "$output" "$derivation" ;;
    esac
  done <"$WORK_DIR/derivations"
  ((problems == 0)) || die "$problems output(s) pull the audit's or the browser's downloads; keep them in their shells"
}

# Sets OVERRIDES, which replace every advisory input of flake.lock by a stand-in folder of its own, and writes each
# stand-in's store path to STAND_IN_PATHS. A stand-in holds only a file with the input's name, so each has its own
# path and no advisory file is found in it.
replace_advisory_inputs() {
  local name folder
  rm -rf "$STAND_INS"
  mkdir -p "$WORK_DIR"
  : >"$STAND_IN_PATHS"
  advisory_input_names >"$WORK_DIR/inputs"
  while read -r name; do
    folder="$STAND_INS/$name"
    mkdir -p "$folder"
    printf '%s\n' "$name" >"$folder/replaced-input"
    OVERRIDES+=(--override-input "$name" "path:$folder")
    stand_in_path "$folder" >>"$STAND_IN_PATHS"
  done <"$WORK_DIR/inputs"
  ((${#OVERRIDES[@]} > 0)) || die "flake.lock has no advisories-* input; update this check with the flake"
  grep -qvE '^/nix/store/[0-9a-z]{32}-source$' "$STAND_IN_PATHS" && die "a stand-in's store path is unknown"
  return 0
}

advisory_input_names() {
  node -e '
    const nodes = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8")).nodes;
    for (const name of Object.keys(nodes)) if (name.startsWith("advisories-")) console.log(name);
  ' "$REPO_ROOT/flake.lock"
}

# Where Nix puts a path input with the folder's content: computed, nothing is added to the store for it.
stand_in_path() {
  local hash
  hash="$(nix hash path "$1")"
  nix-store --print-fixed-path --recursive sha256 "$hash" source
}

# Prints `<role> <output> <derivation>` for every system of the flake output (devShells, packages). Nix notes every
# replaced input on stderr; they go to the log, which a failure points to.
list_derivations() {
  local output=$1 roles=$2
  nix eval --raw "${OVERRIDES[@]}" "$REPO_ROOT#$output" 2>"$NIX_LOG" \
    --apply "outputs: builtins.concatStringsSep \"\" (builtins.attrValues (builtins.mapAttrs ($roles) outputs))" \
    || fail_evaluation "$output"
}

# A matcher for store paths of the named packages, with or without a version or an output after the name.
name_pattern() {
  local IFS='|'
  printf '/[0-9a-z]{32}-(%s)([-.]|$)' "$*"
}

# A control: the closure must show each named package, or the check would not see it either.
require_seen() {
  local output=$1 name
  shift
  for name in "$@"; do
    grep -qE "$(name_pattern "$name")" "$CLOSURE" || die "$output shows no $name; update this check with the flake"
  done
}

# The derivation closure: the derivation itself, every derivation it needs and their sources.
write_closure() {
  local output=$1 derivation=$2
  nix-store --query --requisites "$derivation" >"$CLOSURE"
  grep -qFx "$derivation" "$CLOSURE" || die "the closure of $output could not be read"
}

# A control: the closure must show the stand-in of each advisory input.
require_inputs_seen() {
  local path
  while read -r path; do
    grep -qFx "$path" "$CLOSURE" || die "$1 shows no advisory input (stand-in $path); update this check with the flake"
  done <"$STAND_IN_PATHS"
}

require_kept_out() {
  local found
  found="$(grep -E "$(name_pattern "${AUDIT_PACKAGES[@]}" "${BROWSER_PACKAGES[@]}")" "$CLOSURE"
    grep -Fx -f "$STAND_IN_PATHS" "$CLOSURE")" || true
  if [[ -n "$found" ]]; then
    report_pulled "$1" "$found"
  else
    printf '%s ok %s\n' "$1" "$2"
  fi
}

fail_evaluation() {
  die "evaluating $1 failed: an advisory input read while evaluating, or flake.nix (${NIX_LOG#"$REPO_ROOT"/})"
}

report_pulled() {
  printf '%s pulls:\n%s\n' "$1" "$2" >&2
  problems=$((problems + 1))
}

main "$@"
