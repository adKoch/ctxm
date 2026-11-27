# shellcheck shell=bash
# The web UI's steps for scripts/ (web/; docs/web-ui.md). Sourced after common.sh; runs inside the dev shell.
# npm never installs here: web/node_modules is a link to the packages the flake built from web/package-lock.json.

WEB_DIR="$REPO_ROOT/web"
export WEB_DIR

has_web() {
  [[ -f "$WEB_DIR/package.json" ]]
}

# The server crate embeds web/dist when it is built (crates/server/build.rs), and its tests ask for the pages: built
# without it, they fail on a page that was not served, saying nothing of why. A folder without its index.html is an
# empty or half-written build. The line ends with what that means for the caller's run.
require_built_web_ui_if_any() {
  if has_web && [[ ! -f "$WEB_DIR/dist/index.html" ]]; then
    die "web/dist is missing: the server's tests need the built web UI; run scripts/build.sh first; $1"
  fi
}

# Fills web/node_modules with links to the dev shell's packages, after checking that the shell was built from this
# lock file: a shell entered before the lock changed still holds the old packages. The folder itself stays writable:
# Vite writes its bundled config there (.vite-temp).
link_web_node_modules() {
  require_current_web_lock
  mkdir -p "$WEB_DIR/node_modules"
  drop_stale_web_links
  add_web_links
}

require_current_web_lock() {
  local lock_hash
  [[ -n "${CTXM_WEB_NODE_MODULES:-}" ]] || die "CTXM_WEB_NODE_MODULES is unset; run inside the dev shell (nix develop)"
  lock_hash="$(sha256sum "$WEB_DIR/package-lock.json")"
  if [[ "${lock_hash%% *}" != "${CTXM_WEB_LOCK_SHA256:-}" ]]; then
    die "web/package-lock.json changed since this dev shell was entered; leave it and enter it again (docs/web-ui.md)"
  fi
}

# Removes links into the store that this generation of packages no longer has.
drop_stale_web_links() {
  local entry target
  for entry in "$WEB_DIR/node_modules"/* "$WEB_DIR/node_modules"/.[!.]*; do
    [[ -L "$entry" ]] || continue
    target="$(readlink "$entry")"
    if [[ "$target" == /nix/store/* && "$target" != "$CTXM_WEB_NODE_MODULES"/* ]]; then
      rm "$entry"
    fi
  done
}

add_web_links() {
  local entry link
  for entry in "$CTXM_WEB_NODE_MODULES"/* "$CTXM_WEB_NODE_MODULES"/.[!.]*; do
    [[ -e "$entry" ]] || continue
    link="$WEB_DIR/node_modules/${entry##*/}"
    if [[ -e "$link" && ! -L "$link" ]]; then
      die "web/node_modules/${entry##*/} is not a link to the dev shell's packages; remove web/node_modules (docs/web-ui.md)"
    fi
    if [[ "$(readlink "$link" || true)" != "$entry" ]]; then
      ln -sfn "$entry" "$link"
    fi
  done
}

# Runs a tool from web/node_modules/.bin inside web/.
web_tool() {
  local tool=$1
  shift
  (cd "$WEB_DIR" && "$WEB_DIR/node_modules/.bin/$tool" "$@")
}

# Builds the static files into web/dist/ and checks the page against the server's CSP (web/scripts/check-dist.mjs).
web_build() {
  link_web_node_modules
  web_tool vite build --logLevel warn
  (cd "$WEB_DIR" && node scripts/check-dist.mjs dist)
}

# Format check and lint (Biome), type check (svelte-check), and no HTML rendering of text in web/src.
web_lint() {
  link_web_node_modules
  (cd "$WEB_DIR" && biome ci --colors=off --error-on-warnings .)
  web_tool svelte-check --tsconfig ./tsconfig.json --fail-on-warnings --output machine
  # Template text is never rendered as HTML (docs/api/README.md, Text): no {@html} and no HTML-parsing DOM call.
  if grep -rnE '\{@html|\.innerHTML|\.outerHTML|insertAdjacentHTML|document\.write' "$WEB_DIR/src"; then
    die "web/src renders text as HTML (above); show it as text"
  fi
}

web_test() {
  link_web_node_modules
  web_tool vitest run
}

web_format() {
  (cd "$WEB_DIR" && biome check --write .)
}

# The scripts' own steps: Biome (scripts/biome.json) and the type check (scripts/tsconfig.json) over scripts/**/*.mjs
# and the Node stand-ins, which have no extension. Both tools take files by extension, so each stand-in is checked as a
# copy named <stand-in>.mjs in .cache/script-standins/.
SCRIPT_STANDINS_DIR="$REPO_ROOT/.cache/script-standins"

# Paths of the extension-less stand-ins whose first line starts the interpreter named by $1 (node or bash).
standins_run_by() {
  local path
  while IFS= read -r path; do
    if [[ "$(head -n 1 "$path")" == "#!/usr/bin/env $1" ]]; then
      printf '%s\n' "$path"
    fi
  done < <(find "$REPO_ROOT/scripts" -path '*/tests/standins/*' -type f | sort)
}

copy_standins_for_checking() {
  local path
  rm -rf "$SCRIPT_STANDINS_DIR"
  mkdir -p "$SCRIPT_STANDINS_DIR"
  while IFS= read -r path; do
    cp "$path" "$SCRIPT_STANDINS_DIR/${path##*/}.mjs"
  done < <(standins_run_by node)
}

# Format check and lint (Biome) and type check (tsc) of the scripts' .mjs files and the Node stand-ins.
scripts_mjs_lint() {
  link_web_node_modules
  copy_standins_for_checking
  (cd "$REPO_ROOT" && biome ci --colors=off --error-on-warnings --config-path=scripts "$SCRIPT_STANDINS_DIR")
  (cd "$REPO_ROOT/scripts" && biome ci --colors=off --error-on-warnings .)
  (cd "$REPO_ROOT" && "$WEB_DIR/node_modules/.bin/tsc" -p scripts/tsconfig.json)
}

scripts_mjs_format() {
  (cd "$REPO_ROOT/scripts" && biome check --write --linter-enabled=false .)
  copy_standins_for_checking
  (cd "$REPO_ROOT" && biome check --write --linter-enabled=false --config-path=scripts "$SCRIPT_STANDINS_DIR")
  write_formatted_standins
}

# Puts back each formatted copy that differs from its stand-in.
write_formatted_standins() {
  local path copy
  while IFS= read -r path; do
    copy="$SCRIPT_STANDINS_DIR/${path##*/}.mjs"
    cmp -s "$path" "$copy" || cp "$copy" "$path"
  done < <(standins_run_by node)
}

# Every shell script under scripts/, and the stand-ins written in bash.
shell_script_files() {
  find "$REPO_ROOT/scripts" -name '*.sh' | sort
  standins_run_by bash
}
