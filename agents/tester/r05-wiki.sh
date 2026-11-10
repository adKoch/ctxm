#!/usr/bin/env bash
# 0.5 final, TSK-111: scripts/check-wiki.sh on a temporary copy with one page changed. Usage: r05-wiki.sh   (exit 0 = all held)
set -uo pipefail
W=$(cd "$(dirname "$0")/../.." && pwd); T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir -p "$T/wiki"; cp -r "$W/scripts" "$T/scripts"; cp -r "$W/wiki/pages" "$T/wiki/pages"; cp "$W/wiki/guidelines.md" "$T/wiki/"; cp "$W/flake.nix" "$W/flake.lock" "$T/" 2>/dev/null
fail=0
run() { (cd "$T" && scripts/check-wiki.sh 2>&1); }
out=$(run); rc=$?; echo "unchanged copy: rc=$rc"; [ $rc -eq 0 ] || { echo "FAIL today's wiki: $out"; fail=1; }
P="$T/wiki/pages/development/scripts.md"
cp "$P" "$T/orig.md"
# 1: summary missing (a list right under the title)
awk 'BEGIN{d=0} {print} /^# /&&!d{d=1; print ""; print "- not a sentence"; skip=1}' "$T/orig.md" > "$P"
out=$(run); rc=$?; echo "$out" | head -3; [ $rc -ne 0 ] && echo "$out" | grep -q "development/scripts.md" && echo "ok   111 missing summary fails and names the page" || { echo "FAIL 111 missing summary rc=$rc"; fail=1; }
# 2: bold-led summary sentence
awk 'BEGIN{d=0} {print} /^# /&&!d{d=1; print ""; print "**Bold start** of a one-sentence summary."; print ""}' "$T/orig.md" > "$P"
out=$(run); rc=$?; echo "bold: rc=$rc $(echo "$out" | head -2)"; [ $rc -eq 0 ] && echo "ok   111 bold-led summary accepted" || { echo "FAIL 111 bold summary rejected"; fail=1; }
# 3: heading right under the title
awk 'BEGIN{d=0} {print} /^# /&&!d{d=1; print ""; print "## Sub"}' "$T/orig.md" > "$P"
out=$(run); rc=$?; [ $rc -ne 0 ] && echo "ok   111 heading under title fails" || { echo "FAIL 111 heading accepted"; fail=1; }
exit $fail
