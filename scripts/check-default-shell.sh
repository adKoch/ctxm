#!/usr/bin/env bash
# Fails when the default dev shell or the released ctxm would pull what belongs in the audit or browser shell:
# Chromium, cargo-audit, osv-scanner, the npm advisory database or an advisory input of flake.lock (REQ-012;
# wiki/pages/architecture/toolchain/shells.md). It reads derivations only, so it builds and fetches nothing. On
# success it prints each checked derivation: equal output before and after a flake change means neither changed.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"

readonly SYSTEMS=(x86_64-linux aarch64-linux)
readonly OUTPUTS=(devShells.%s.default packages.%s.ctxm)
# Store names of the audit and browser shells' packages; `cargo-auditable` is a different package.
readonly HEAVY_NAME='/[0-9a-z]{32}-(chromium|cargo-audit|osv-scanner|npm-advisories)([-.]|$)'
problems=0

main() {
  local advisory_paths system output
  advisory_paths="$(advisory_input_paths)"
  [[ -n "$advisory_paths" ]] || die "flake.lock has no advisories-* input; update this check with the flake"
  for system in "${SYSTEMS[@]}"; do
    for output in "${OUTPUTS[@]}"; do
      # shellcheck disable=SC2059 # the outputs are formats on purpose: one per system
      check_output "$(printf "$output" "$system")" "$advisory_paths"
    done
  done
  ((problems == 0)) || die "$problems output(s) pull the audit's or the browser's downloads; keep them in their shells"
}

# The store path of each advisory input, computed from its locked hash: nothing is fetched to know it.
advisory_input_paths() {
  local hash
  for hash in $(advisory_input_hashes); do
    nix-store --print-fixed-path --recursive sha256 "$hash" source
  done
}

advisory_input_hashes() {
  node -e '
    const nodes = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8")).nodes;
    for (const [name, node] of Object.entries(nodes))
      if (name.startsWith("advisories-")) console.log(node.locked.narHash);
  ' "$REPO_ROOT/flake.lock"
}

check_output() {
  local output=$1 advisory_paths=$2 closure found
  closure="$(nix path-info --derivation --recursive "$REPO_ROOT#$output")"
  found="$(grep -E "$HEAVY_NAME" <<<"$closure"; grep -Fx -f <(printf '%s\n' "$advisory_paths") <<<"$closure")" || true
  if [[ -n "$found" ]]; then
    report_heavy "$output" "$found"
  else
    printf '%s ok %s\n' "$output" "$(nix path-info --derivation "$REPO_ROOT#$output")"
  fi
}

report_heavy() {
  printf '%s pulls:\n%s\n' "$1" "$2" >&2
  problems=$((problems + 1))
}

main "$@"
