#!/usr/bin/env bash
# Writes THIRD-PARTY-NOTICES from the locked dependencies (docs/packaging.md). Run it after a dependency changes;
# scripts/check-notices.sh fails until then.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/notices.sh
source "$REPO_ROOT/scripts/lib/notices.sh"
write_notices "$NOTICES_FILE"
printf 'wrote %s\n' "${NOTICES_FILE#"$REPO_ROOT"/}"
