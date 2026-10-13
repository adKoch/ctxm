#!/usr/bin/env bash
# Fresh temporary root, setup, then the browser check. Output: <scratch>/browser.out and screenshots in <scratch>/shots.
set -uo pipefail
W=/home/adam/projects/context-manager/.claude/worktrees/agent-a5d018f353a45c03f
S=${1:?scratch dir}
rm -rf "$S/m4root" "$S/shots"; mkdir -p "$S/m4root" "$S/shots"
"$W/agents/tester/m4-setup.sh" "$S/m4root" "$W/target/debug/ctxm" >/dev/null 2>&1
"$W/agents/tester/m4-hostile-setup.sh" "$S/m4root" "$W/target/debug/ctxm" > "$S/hostile-setup.out" 2>&1
cd "$W" && nix develop -c node "$W/agents/tester/m4-browser.mjs" "$S/m4root" "$W/target/debug/ctxm" "$S/shots" > "$S/browser.out" 2>&1
echo "--- ctxm status game"
env -i PATH="$PATH" HOME="$S/m4root/home" CTXM_LIBRARY="$S/m4root/lib" "$W/target/debug/ctxm" -C "$S/m4root/game" status
echo "rc=$?"
for d in "$S"/m4root/ho*ir; do
  echo "--- ctxm status hostile project"
  env -i PATH="$PATH" HOME="$S/m4root/home" CTXM_LIBRARY="$S/m4root/lib" "$W/target/debug/ctxm" -C "$d" status; echo "rc=$?"
  cat -A "$d"/ev*il.txt
done
echo "--- library"; cat "$S/m4root/lib/local/templates/combo-link/template.toml"
echo "--- win.txt"; cat -A "$S/m4root/game/win.txt"
echo "--- tabs.txt"; cat -A "$S/m4root/game/tabs.txt"
echo "--- CLAUDE.md"; cat -A "$S/m4root/game/CLAUDE.md"
