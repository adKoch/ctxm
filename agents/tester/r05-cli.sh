#!/usr/bin/env bash
# 0.5 final: CLI scenarios of TSK-105..109, 117 on real temporary projects. Usage: r05-cli.sh <ctxm>   (exit 0 = all held)
set -uo pipefail
B=$(realpath "${1:?ctxm}"); T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export HOME=$T/home CTXM_LIBRARY=$T/lib GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mkdir -p "$HOME"; fail=0
ok() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: expected [$3] got [$2]"; fail=1; fi; }
has() { if grep -qF -- "$3" <<<"$2"; then echo "ok   $1"; else echo "FAIL $1: missing [$3] in: $2"; fail=1; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then echo "FAIL $1: unexpected [$3] in: $2"; fail=1; else echo "ok   $1"; fi; }
commits() { git -C "$CTXM_LIBRARY" rev-list --count HEAD; }
"$B" library init >/dev/null
mkdir -p "$T/src/.claude/agents" "$T/src/scripts"
printf '# Base\n\nrules\n' > "$T/src/CLAUDE.md"
printf '{\n    "permissions": {"allow": ["Bash(ls)", "Bash(git status)"]},\n    "model": "opus",\n    "hooks": {"Stop": [{"cmd": "x"}]}\n}\n' > "$T/src/.claude/settings.json"
printf '# worker\n' > "$T/src/.claude/agents/worker.md"
printf '#!/bin/sh\necho hi\n' > "$T/src/scripts/check.sh"; chmod +x "$T/src/scripts/check.sh"
"$B" template new base >/dev/null
before=$(commits)
"$B" template add base "$T/src" 2>&1
after=$(commits)
ok "TSK-109 one commit" "$((after-before))" "1"
show=$("$B" show base 2>&1); echo "$show"
has "109 settings json-merge" "$show" "json-merge"
has "109 script replace" "$show" "replace"
has "109 CAN RUN CODE" "$show" "CAN RUN CODE"
for t in CLAUDE.md .claude/settings.json .claude/agents/worker.md scripts/check.sh; do has "109 target $t" "$show" "$t"; done
n=$(commits)
"$B" template add base "$T/src" >/dev/null 2>"$T/err"; ok "109 rerun exit" "$?" "1"; echo "  $(cat "$T/err")"
ok "109 rerun unchanged" "$(commits)" "$n"
"$B" template add base "$T/no-such-thing" >/dev/null 2>"$T/err"; ok "117 exit" "$?" "1"
has "117 says does not exist" "$(cat "$T/err")" "does not exist"; hasnt "117 not misleading" "$(cat "$T/err")" "needs --target"
ok "117 unchanged" "$(commits)" "$n"
mkdir -p "$T/src2"; printf 'k=1\n' > "$T/src2/a.cfg"; printf '{"a":1}\n' > "$T/src2/x.json"
"$B" template new two >/dev/null; "$B" template add two "$T/src2" --merge-type skip-if-exists >/dev/null 2>&1
s=$("$B" show two); has "109 cfg skip-if-exists" "$s" "skip-if-exists"; has "109 json default kept" "$s" "json-merge"
P=$T/proj; mkdir -p "$P/.claude"; cd "$P" || exit 1
printf '{\n    "model": "haiku",\n    "permissions": {"allow": ["Bash(ls)", "Bash(mine)"]}\n}\n' > .claude/settings.json
printf 'y\n' | "$B" apply base >/dev/null 2>&1
echo "--- applied settings"; cat .claude/settings.json
has "105 model stays" "$(cat .claude/settings.json)" '"model": "haiku"'
has "105 hook added" "$(cat .claude/settings.json)" '"Stop"'
has "105 own perm kept" "$(cat .claude/settings.json)" 'Bash(mine)'
has "105 template perm added" "$(cat .claude/settings.json)" 'Bash(git status)'
has "105 indent 4 kept" "$(cat .claude/settings.json)" '    "model"'
printf '{"a": \n' > .claude/settings.json; cp .claude/settings.json "$T/inv"
"$B" --porcelain apply base --dry-run 2>&1 | grep -a warning
ok "105 invalid unchanged" "$(cat .claude/settings.json)" "$(cat "$T/inv")"
exit $fail
