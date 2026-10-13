# shellcheck shell=bash
# Third-party notices (docs/packaging.md). Sourced after common.sh; runs inside the dev shell.
# cargo-about lists the release binary's crates with their license texts from the local crate sources (offline,
# locked); scripts/notices/render.mjs adds libgit2's and zlib's bundled C code, musl, the Rust standard library and
# the web UI's npm packages.

NOTICES_FILE="$REPO_ROOT/THIRD-PARTY-NOTICES"
NOTICES_DIR="$REPO_ROOT/scripts/notices"
export NOTICES_FILE NOTICES_DIR

# Writes the notices to the given file; fails when a component's license cannot be read or is not accepted.
write_notices() {
  local target=$1 crates_json="$CACHE_DIR/notices/crates.json"
  mkdir -p "$CACHE_DIR/notices"
  (cd "$REPO_ROOT" && cargo about generate --frozen --fail --format json \
    --manifest-path crates/cli/Cargo.toml --config "$NOTICES_DIR/about.toml" --output-file "$crates_json")
  node "$NOTICES_DIR/render.mjs" "$crates_json" >"$target.partial"
  mv "$target.partial" "$target"
}
