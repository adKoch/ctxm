#!/usr/bin/env bash
# Release journey (v0.1 final testing): drives the PACKAGED ctxm (`nix build`, static musl) as the owner would,
# in a temporary home and project, never a real one.
# Usage: tests/e2e/release/journey.sh <path to ctxm>   (exit 0 = every expectation held)
set -uo pipefail
B=$(realpath "${1:?path to ctxm}")
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export HOME=$T/home XDG_CONFIG_HOME=$T/home/.config XDG_DATA_HOME=$T/home/.local/share
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset CTXM_LIBRARY; mkdir -p "$HOME"
fail=0
ok() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: expected [$3] got [$2]"; fail=1; fi; }
has() { if grep -qF -- "$3" <<<"$2"; then echo "ok   $1"; else echo "FAIL $1: missing [$3] in: $2"; fail=1; fi; }
lib_commit() { git -C "$L" add -A >/dev/null; git -C "$L" commit -qm "$1"; }
L=$T/lib P=$T/proj
mkdir -p "$P"
"$B" config library "$L" >/dev/null; ok "config library" $? 0
"$B" library init >/dev/null; ok "library init" $? 0
"$B" library init >/dev/null 2>&1; ok "library init twice refuses" $? 1
mkdir -p "$L/local/templates/rust" "$L/local/fragments/rust"
cat >"$L/local/templates/rust/template.toml" <<'X'
[[entry]]
fragment = "rust/claude.md"
target = "CLAUDE.md"
[[entry]]
fragment = "rust/rustfmt.toml"
target = "rustfmt.toml"
[[entry]]
fragment = "rust/check.sh"
target = "check.sh"
X
printf '## Rules\n\nBe brief.\n' >"$L/local/fragments/rust/claude.md"
printf 'edition = "2021"\n# width\nmax_width = 100\n' >"$L/local/fragments/rust/rustfmt.toml"
printf '#!/bin/sh\necho ok\n' >"$L/local/fragments/rust/check.sh"; chmod +x "$L/local/fragments/rust/check.sh"
lib_commit rust
has "templates lists it" "$("$B" templates)" rust
has "show flattens" "$("$B" show rust)" rustfmt.toml
printf '# Mine\n\n## Notes\n\nmy notes\n' >"$P/CLAUDE.md"
printf 'max_width = 80\n' >"$P/rustfmt.toml"
cd "$P" || exit 1
plan=$("$B" apply rust --dry-run); ok "dry-run" $? 0
has "review flags code-running" "$plan" "CAN RUN CODE"
ok "dry-run wrote nothing" "$(ls -A | tr '\n' ' ')" "CLAUDE.md rustfmt.toml "
echo n | "$B" apply rust >/dev/null 2>&1; ok "decline exits 3" $? 3
echo y | "$B" apply rust >/dev/null 2>&1; ok "apply" $? 0
ok "user section kept first" "$(head -1 CLAUDE.md)" "# Mine"
has "template section added" "$(cat CLAUDE.md)" "Be brief."
has "toml key-merge keeps user value" "$(cat rustfmt.toml)" "max_width = 80"
if [ -x check.sh ]; then echo "ok   executable bit"; else echo "FAIL executable bit"; fail=1; fi
"$B" status >/dev/null; ok "status clean" $? 0
echo y | "$B" apply rust >/dev/null 2>&1; ok "second apply refused" $? 1
# user edits and a template change: clean update
sed -i 's/my notes/my own notes/' CLAUDE.md
printf '## Rules\n\nBe brief.\n\n## Style\n\nTiny.\n' >"$L/local/fragments/rust/claude.md"
lib_commit style
echo y | "$B" update >/dev/null 2>&1; ok "clean update" $? 0
has "user edit kept" "$(cat CLAUDE.md)" "my own notes"
has "template change arrived" "$(cat CLAUDE.md)" "Tiny."
# conflicting update
sed -i 's/Tiny\./Huge./' CLAUDE.md
printf '## Rules\n\nBe brief.\n\n## Style\n\nSmall.\n' >"$L/local/fragments/rust/claude.md"
lib_commit style2
echo y | "$B" update >/dev/null 2>&1; ok "conflicting update exits 2" $? 2
"$B" status >/dev/null; ok "status exits 2" $? 2
"$B" resolve CLAUDE.md >/dev/null 2>&1; ok "resolve refused with markers" $? 1
grep -v '^\(<<<<<<<\|=======\|>>>>>>>\|||||||\)' CLAUDE.md | sed '/^Small\.$/d;/^Tiny\.$/d' >x; mv x CLAUDE.md
"$B" resolve CLAUDE.md >/dev/null 2>&1; ok "resolve" $? 0
"$B" status >/dev/null; ok "status clean after resolve" $? 0
# unapply keeps the user's work
echo y | "$B" unapply >/dev/null 2>&1; ok "unapply" $? 0
if [ -e check.sh ]; then echo "FAIL check.sh left"; fail=1; else echo "ok   created file removed"; fi
# the user's edit inside the template's part cannot be taken out cleanly: CLAUDE.md is kept, its original stays
if [ -d .ctxm ]; then echo "ok   .ctxm kept for the file left"; else echo "FAIL .ctxm gone while a file is kept"; fail=1; fi
echo y | "$B" unapply --take-original CLAUDE.md >/dev/null 2>&1; ok "take original" $? 0
has "original back" "$(cat CLAUDE.md)" "my notes"
if [ -d .ctxm ]; then echo "FAIL .ctxm left"; fail=1; else echo "ok   .ctxm gone"; fi
ok "toml back to the user's" "$(cat rustfmt.toml)" "max_width = 80"
# serve: token required, API up
"$B" serve --port 0 >"$T/serve.out" 2>&1 & pid=$!
for _ in $(seq 50); do grep -q 'token=' "$T/serve.out" && break; sleep 0.1; done
url=$(grep -o 'http://[^ ]*' "$T/serve.out" | head -1); base=${url%%/#*}; tok=${url##*token=}
ok "no token -> 401" "$(curl -s -o /dev/null -w '%{http_code}' "$base/api/v1/templates")" 401
ok "token -> 200" "$(curl -s -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $tok" "$base/api/v1/templates")" 200
ok "page served" "$(curl -s -o /dev/null -w '%{http_code}' "$base/")" 200
kill "$pid"; wait "$pid" 2>/dev/null
exit $fail
