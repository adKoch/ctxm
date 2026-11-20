#!/usr/bin/env bash
# Validates the API contract docs/api/openapi.yaml as OpenAPI 3.x with vacuum (rules: docs/api/ruleset.yaml).
# Fails on an invalid document, an example that does not match its schema, or any warning. Offline: no remote
# reference is fetched. Usage: scripts/check-api.sh [<openapi file>] (default docs/api/openapi.yaml).
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"

readonly SPEC="${1:-$REPO_ROOT/docs/api/openapi.yaml}"
readonly RULESET="$REPO_ROOT/docs/api/ruleset.yaml"

[[ -f "$SPEC" ]] || die "no API contract at $SPEC"
# vacuum also accepts Swagger 2.0; the contract must be OpenAPI 3.x.
grep -Eq "^openapi: *['\"]?3\.[0-9]+\.[0-9]+['\"]? *$" "$SPEC" || die "$SPEC does not declare openapi: 3.x"

vacuum lint --no-banner --no-style --details --remote=false --fail-severity warn --ruleset "$RULESET" "$SPEC"
