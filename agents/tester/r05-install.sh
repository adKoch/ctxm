#!/usr/bin/env bash
# 0.5 final: scripts/install.sh scenarios (TSK-110, 116, 118) into temporary folders. Usage: r05-install.sh   (exit 0 = all held)
set -uo pipefail
W=$(cd "$(dirname "$0")/../.." && pwd); T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
fail=0
has() { if grep -qF -- "$3" <<<"$2"; then echo "ok   $1"; else echo "FAIL $1: missing [$3] in: $2"; fail=1; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then echo "FAIL $1: unexpected [$3] in: $2"; fail=1; else echo "ok   $1"; fi; }
SYS=/run/current-system/sw/bin:/usr/bin
export HOME=$T/home; mkdir -p "$HOME"

# 110: default-less install into another folder, ctxm runs from elsewhere; target folder on PATH
out=$(PATH="$T/bin1:$SYS" "$W/scripts/install.sh" "$T/bin1" 2>&1); echo "$out"
has "110 installed" "$out" "installed ctxm"
has "110 on PATH" "$out" "is on your PATH"
v=$(cd / && PATH="$T/bin1" "$T/bin1/ctxm" --version); echo "version: $v"
# 110: replace an older one
printf '#!/bin/sh\necho ctxm 0.0.1\n' > "$T/bin1/ctxm"; chmod +x "$T/bin1/ctxm"
out=$(PATH="$T/bin1:$SYS" "$W/scripts/install.sh" "$T/bin1" 2>&1)
has "110 replaces older" "$out" "replacing $T/bin1/ctxm (ctxm 0.0.1)"
# not on PATH
out=$(PATH="$SYS" "$W/scripts/install.sh" "$T/bin1" 2>&1); has "110 not on PATH" "$out" "not"; echo "$out" | tail -4
# 116: a different ctxm earlier
mkdir -p "$T/early"; printf '#!/bin/sh\necho ctxm 9.9.9\n' > "$T/early/ctxm"; chmod +x "$T/early/ctxm"
out=$(PATH="$T/early:$T/bin1:$SYS" "$W/scripts/install.sh" "$T/bin1" 2>&1); echo "$out" | tail -4
has "116/118 names the other" "$out" "$T/early/ctxm"; has "118 with version" "$out" "9.9.9"
# 118: a link to the installed one earlier
mkdir -p "$T/linkdir"; ln -s "$T/bin1/ctxm" "$T/linkdir/ctxm"
out=$(PATH="$T/linkdir:$T/bin1:$SYS" "$W/scripts/install.sh" "$T/bin1" 2>&1); echo "$out" | tail -4
hasnt "118 link not another" "$out" "$T/linkdir/ctxm"; has "118 runs from any folder" "$out" "run ctxm from any folder"
# 110/116: failing build leaves the old one and creates no folder
mkdir -p "$T/stub"; printf '#!/bin/sh\nexit 1\n' > "$T/stub/nix"; chmod +x "$T/stub/nix"
before=$(cat "$T/bin1/ctxm" | wc -c)
out=$(PATH="$T/stub:$SYS" "$W/scripts/install.sh" "$T/newdir/sub" 2>&1); rc=$?; echo "rc=$rc"; echo "$out" | tail -2
[ "$rc" -ne 0 ] && echo "ok   116 nonzero" || { echo "FAIL 116 exit"; fail=1; }
[ ! -e "$T/newdir" ] && echo "ok   116 no folder" || { echo "FAIL 116 folder created"; fail=1; }
out=$(PATH="$T/stub:$SYS" "$W/scripts/install.sh" "$T/bin1" 2>&1); rc=$?
[ "$rc" -ne 0 ] && [ "$(wc -c < "$T/bin1/ctxm")" = "$before" ] && echo "ok   110 old unchanged" || { echo "FAIL 110 old changed"; fail=1; }
ls -A "$T/bin1"
exit $fail
