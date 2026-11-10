#!/usr/bin/env bash
# Release 0.1 scenarios that no other e2e test drives through the packaged binary (v0.1 final testing).
# Usage: tests/e2e/release/scenarios.sh <path to ctxm>   (exit 0 = every expectation held)
set -uo pipefail
B=$(realpath "${1:?path to ctxm}")
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export HOME=$T/home XDG_CONFIG_HOME=$T/home/.config XDG_DATA_HOME=$T/home/.local/share
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset CTXM_LIBRARY; mkdir -p "$HOME"
fail=0
ok() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: expected [$3] got [$2]"; fail=1; fi; }
has() { if grep -qF -- "$3" <<<"$2"; then echo "ok   $1"; else echo "FAIL $1: missing [$3] in: $2"; fail=1; fi; }
mode() { stat -c %a "$1"; }
L=$T/lib
lib_commit() { git -C "$L" add -A >/dev/null; git -C "$L" commit -qm "$1"; }
"$B" config library "$L" >/dev/null; "$B" library init >/dev/null
mkdir -p "$L/local/templates/t" "$L/local/fragments/t"

# TSK-021: one binary that runs on a clean system
ok "TSK-021 clean env runs" "$(env -i "$B" --version)" "ctxm 0.5.0"
has "TSK-021 static binary" "$( (ldd "$B" 2>&1 || true) | tr '\n' ' ')" "statically linked"

# template: a script (becomes executable), a plain file the user already has executable, a plain new file
cat >"$L/local/templates/t/template.toml" <<'X'
[[entry]]
fragment = "t/run.sh"
target = "run.sh"
merge-type = "replace"
[[entry]]
fragment = "t/tool.sh"
target = "tool.sh"
merge-type = "replace"
[[entry]]
fragment = "t/notes.md"
target = "notes.md"
X
printf '#!/bin/sh\necho run\n' >"$L/local/fragments/t/run.sh"; chmod +x "$L/local/fragments/t/run.sh"
printf '#!/bin/sh\necho tool-new\n' >"$L/local/fragments/t/tool.sh"
printf '## A\n\nline\n' >"$L/local/fragments/t/notes.md"
lib_commit t
P="$T/proj[1]*"; mkdir -p "$P"; cd "$P" || exit 1   # TSK-043: glob characters in the folder name
printf 'echo mine\n' >run.sh; chmod 644 run.sh                 # plain original, template makes it executable
printf '#!/bin/sh\necho tool-old\n' >tool.sh; chmod 755 tool.sh  # executable original, template's is plain
printf '# Mine\n' >notes.md; chmod 600 notes.md                 # private mode must survive a merge
printf 'x' >unrelated.txt; before=$(cksum <unrelated.txt)
# an uncommitted/untracked project: update --all must warn later
git init -q . && git add -A && git commit -qm base
out=$("$B" apply t --dry-run); has "TSK-031 EXECUTABLE named in review" "$out" EXECUTABLE
echo y | "$B" apply t >/dev/null 2>&1; ok "apply" $? 0
ok "TSK-028 plain original made executable by template" "$(mode run.sh)" 755
ok "TSK-028 existing mode kept on merge" "$(mode notes.md)" 600
ok "TSK-028 unrelated untouched" "$(cksum <unrelated.txt)" "$before"
has "TSK-043 glob folder registered" "$(cat "$XDG_DATA_HOME"/ctxm/* 2>/dev/null)" "proj[1]*"

# TSK-044: an update whose template drops the executable bit
chmod -x "$L/local/fragments/t/run.sh"; printf '#!/bin/sh\necho run2\n' >"$L/local/fragments/t/run.sh"; lib_commit plain
echo y | "$B" update >/dev/null 2>&1; ok "update" $? 0
ok "TSK-044 an update keeps an existing bit (only a restore clears it)" "$(mode run.sh)" 755
# update --all warns about untracked/uncommitted edits (TSK-043) after its review
printf 'new\n' >new-untracked.txt
chmod +x "$L/local/fragments/t/run.sh"; lib_commit exec-again
all=$(echo n | "$B" update --all t 2>&1); has "TSK-043 uncommitted warned" "$all" "uncommitted changes in git"
echo y | "$B" update >/dev/null 2>&1

# TSK-040/045: unapply restores each original's flag; created files and folders go
echo y | "$B" unapply >/dev/null 2>&1; ok "unapply" $? 0
ok "TSK-040 plain original comes back plain" "$(mode run.sh)" 644
ok "TSK-040 executable original stays executable" "$(mode tool.sh)" 755
has "TSK-040 original content" "$(cat tool.sh)" tool-old
[ ! -d .ctxm ]; ok "TSK-044 .ctxm gone" $? 0

# TSK-045: folders the apply created
mkdir -p "$L/local/fragments/n" "$L/local/templates/nest"
printf 'echo a\n' >"$L/local/fragments/n/a.sh"
printf '[[entry]]\nfragment = "n/a.sh"\ntarget = ".claude/hooks/a.sh"\n' >"$L/local/templates/nest/template.toml"
lib_commit nest
Q=$T/q; mkdir -p "$Q/keep"; cd "$Q" || exit 1
echo y | "$B" apply nest >/dev/null 2>&1; echo y | "$B" unapply >/dev/null 2>&1
ok "TSK-045 created folders removed, user's stay" "$(ls -A | tr '\n' ' ')" "keep "

# TSK-046/018: the local server over the same project registry
cd "$P" || exit 1; echo y | "$B" apply t >/dev/null 2>&1; echo edited >>notes.md
"$B" serve --port 0 >"$T/serve.out" 2>&1 & pid=$!
for _ in $(seq 50); do grep -q 'token=' "$T/serve.out" && break; sleep 0.1; done
url=$(grep -o 'http://[^ ]*' "$T/serve.out" | head -1); base=${url%%/#*}/api/v1; tok=${url##*token=}
get() { curl -s -G -H "Authorization: Bearer $tok" "$@"; }
has "TSK-046 projects lists it with its template" "$(get "$base/projects")" '"t"'
has "TSK-020 status over the API" "$(get "$base/projects/status" --data-urlencode "project=$P")" notes.md
has "TSK-020 local diff over the API" "$(get "$base/projects/diff" --data-urlencode "project=$P")" edited
has "TSK-019 template preview over the API" "$(get "$base/templates/detail" --data-urlencode "name=t")" run.sh
ok "TSK-018 foreign host refused" "$(curl -s -o /dev/null -w '%{http_code}' -H "Host: evil.example" -H "Authorization: Bearer $tok" "$base/projects")" 403
kill "$pid"; wait "$pid" 2>/dev/null

# TSK-083: a template written from the command line, one commit per step, then applied
commits() { git -C "$L" rev-list --count HEAD; }
W=$T/w; mkdir -p "$W"; cd "$W" || exit 1
printf '# Written\n' >CLAUDE.md; printf '#!/bin/sh\nexit 0\n' >hook.sh; chmod +x hook.sh
before=$(commits)
has "TSK-083 new" "$("$B" template new written --description "Written here" 2>&1)" "Created template written"
has "TSK-083 add" "$("$B" template add written CLAUDE.md --target CLAUDE.md --merge-type markdown-merge 2>&1)" \
  "add        CLAUDE.md (markdown-merge) from written/CLAUDE.md"
hook=$("$B" --porcelain template add written hook.sh --target .claude/hooks/h.sh --merge-type replace)
has "TSK-083 code marked" "$hook" "mark	.claude/hooks/h.sh	executable"
ok "TSK-083 one commit per step" "$(commits)" "$((before + 3))"
"$B" template add written CLAUDE.md --target .git/x --merge-type replace --as y >/dev/null 2>&1
ok "TSK-083 target in .git refused" $? 1
ok "TSK-083 refusal leaves the library" "$(commits)" "$((before + 3))"
has "TSK-083 show" "$("$B" show written 2>&1)" "written/hook.sh -> .claude/hooks/h.sh (replace)"
mkdir -p "$T/wp"; cd "$T/wp" || exit 1
echo y | "$B" apply written >/dev/null 2>&1; ok "TSK-083 apply" $? 0
ok "TSK-083 hook applied executable" "$(mode .claude/hooks/h.sh)" 755
exit $fail
