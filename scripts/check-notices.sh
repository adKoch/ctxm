#!/usr/bin/env bash
# Fails when THIRD-PARTY-NOTICES is not what scripts/notices.sh writes from the locked dependencies: a dependency
# added, removed or updated without its notice, or the file edited by hand (docs/packaging.md).
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/notices.sh
source "$REPO_ROOT/scripts/lib/notices.sh"

readonly EXPECTED="$CACHE_DIR/notices/THIRD-PARTY-NOTICES"

report_stale_notices() {
  diff -u "$NOTICES_FILE" "$EXPECTED" | head -40 >&2 || true
  die "THIRD-PARTY-NOTICES is out of date (diff above: from the file to what it should be); run scripts/notices.sh"
}

write_notices "$EXPECTED"
cmp -s "$NOTICES_FILE" "$EXPECTED" || report_stale_notices
printf 'THIRD-PARTY-NOTICES is up to date\n'
