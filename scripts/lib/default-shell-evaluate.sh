# shellcheck shell=bash
# The evaluating half of scripts/check-default-shell.sh: the advisory inputs of flake.lock, their stand-ins and the
# derivations the flake's outputs give with each set of stand-ins. Sourced after common.sh, with WORK_DIR, STAND_INS
# and NIX_LOG set.

# Per system, Nix functions printing each output with its role and its derivation; for a named shell (every one but
# `default`) its CTXM_SHELL and its CTXM_FLAKE_HASH, each empty when it sets none; and the variables that must be
# store paths. The `${…}` are Nix's.
# shellcheck disable=SC2016
readonly SHELL_ROLES='system: shells: "audit devShells.${system}.audit ${shells.audit.drvPath}
browser devShells.${system}.browser ${shells.browser.drvPath}
checked devShells.${system}.default ${shells.default.drvPath}
variable devShells.${system}.default.CTXM_SCRIPT ${shells.default.CTXM_SCRIPT or ""}
variable devShells.${system}.default.CTXM_SETPRIV ${shells.default.CTXM_SETPRIV or ""}
variable devShells.${system}.browser.CTXM_SCRIPT ${shells.browser.CTXM_SCRIPT or ""}
variable devShells.${system}.browser.CTXM_SETPRIV ${shells.browser.CTXM_SETPRIV or ""}
variable devShells.${system}.browser.CTXM_CHROMIUM ${shells.browser.CTXM_CHROMIUM or ""}
variable devShells.${system}.audit.CTXM_CARGO_AUDIT ${shells.audit.CTXM_CARGO_AUDIT or ""}
variable devShells.${system}.audit.CTXM_OSV_SCANNER ${shells.audit.CTXM_OSV_SCANNER or ""}
" + builtins.concatStringsSep "" (map (name: "named devShells.${system}.${name} ${shells.${name}.CTXM_SHELL or ""}
flakehash devShells.${system}.${name} ${shells.${name}.CTXM_FLAKE_HASH or ""}
") (builtins.filter (name: name != "default") (builtins.attrNames shells)))'
# shellcheck disable=SC2016
readonly PACKAGE_ROLES='system: packages: "checked packages.${system}.ctxm ${packages.ctxm.drvPath}
checked packages.${system}.release-source ${packages.release-source.drvPath}
"'

# Prints `<name> <narHash>` of each advisory input of flake.lock; a name becomes a folder, so it is checked first.
list_advisory_inputs() {
  local records name hash
  records="$(advisory_input_records)"
  [[ -n "$records" ]] || die "flake.lock has no advisories-* input; update this check with the flake"
  while read -r name hash; do
    [[ "$name" =~ ^advisories-[A-Za-z0-9_-]+$ ]] || die "flake.lock has an advisory input with an unusual name"
    [[ "$hash" =~ ^sha256-[A-Za-z0-9+/]+=*$ ]] || die "the lock of $name has no narHash; update this check with the flake"
    printf '%s %s\n' "$name" "$hash"
  done <<<"$records"
}

advisory_input_records() {
  node -e '
    const nodes = JSON.parse(require("node:fs").readFileSync(process.argv[1], "utf8")).nodes;
    for (const name of Object.keys(nodes)) if (name.startsWith("advisories-")) console.log(name, nodes[name].locked?.narHash);
  ' "$REPO_ROOT/flake.lock"
}

# One stand-in folder per input for the set: a file with the input's name and the given content, dated at the given
# second, so each stand-in has its own content, store path and date. Its `--override-input` arguments go to a file.
# Usage: make_stand_ins <set> <content> <seconds>
make_stand_ins() {
  local set=$1 content=$2 seconds=$3 name folder
  : >"$WORK_DIR/overrides-$set"
  while read -r name _; do
    folder="$STAND_INS/$set/$name"
    mkdir -p "$folder"
    printf '%s %s\n' "$name" "$content" >"$folder/replaced-input"
    touch -d "@$seconds" "$folder/replaced-input" "$folder"
    printf '%s\n' --override-input "$name" "path:$folder" >>"$WORK_DIR/overrides-$set"
  done <"$WORK_DIR/inputs"
}

# Prints `<role> <output> <derivation, name or value>` for every system, with the set's stand-ins. Nix notes every
# replaced input on stderr; they go to the log, which a failure points to.
list_derivations() {
  local set=$1 overrides
  mapfile -t overrides <"$WORK_DIR/overrides-$set"
  evaluate devShells "$SHELL_ROLES" "${overrides[@]}"
  evaluate packages "$PACKAGE_ROLES" "${overrides[@]}"
}

# Prints `<input> <seconds>` for each advisory input: the date the host's Nix gives the set's stand-in, as its
# flake metadata says. Nothing is fetched and flake.lock is not written.
list_stand_in_dates() {
  local overrides
  mapfile -t overrides <"$WORK_DIR/overrides-$1"
  nix flake metadata --json --no-write-lock-file "${overrides[@]}" "$REPO_ROOT" 2>"$NIX_LOG" \
    | jq -r '.locks.nodes | to_entries[] | select(.key | startswith("advisories-"))
      | "\(.key) \(.value.locked.lastModified)"' \
    || die "the dates of the stand-ins could not be read from the flake's metadata (${NIX_LOG#"$REPO_ROOT"/})"
}

evaluate() {
  local output=$1 roles=$2
  shift 2
  nix eval --raw "$@" "$REPO_ROOT#$output" 2>"$NIX_LOG" \
    --apply "outputs: builtins.concatStringsSep \"\" (builtins.attrValues (builtins.mapAttrs ($roles) outputs))" \
    || die "evaluating $output failed: an advisory file read, or flake.nix or nix/ (${NIX_LOG#"$REPO_ROOT"/})"
}

# Writes where Nix puts each stand-in of the set, one path per line.
write_stand_in_paths() {
  local name
  while read -r name _; do
    store_path_of_folder "$STAND_INS/$1/$name"
  done <"$WORK_DIR/inputs" >"$WORK_DIR/stand-in-paths"
}

# Writes where Nix puts each input as the lock records it: the path a fetch by the flake's own code (`fetchTree`)
# would give, which no stand-in replaces. Computed from the locked hash, so nothing is fetched.
write_locked_paths() {
  local hash
  while read -r _ hash; do
    nix-store --print-fixed-path --recursive sha256 "$hash" source
  done <"$WORK_DIR/inputs" >"$WORK_DIR/locked-paths"
}

# The evaluation copied each stand-in into the store; it must be where this check computes it, or the closures
# cannot show it.
require_stand_ins_placed() {
  local path
  while read -r path; do
    [[ -d "$path" ]] || die "the host's Nix stored a stand-in elsewhere than computed ($path)"
  done <"$WORK_DIR/stand-in-paths"
}

# Where Nix puts a path input with the folder's content.
store_path_of_folder() {
  local hash
  hash="$(nix hash path "$1")"
  nix-store --print-fixed-path --recursive sha256 "$hash" source
}
