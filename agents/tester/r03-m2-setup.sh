#!/usr/bin/env bash
# 0.3 milestone 2 setup (after m4-setup, m4-hostile-setup, r03-m1-setup): templates a, b, c, clash (same fragment+target as rust),
# desc (multi-line Markdown description), hdesc (hostile description). Usage: r03-m2-setup.sh <root>
set -euo pipefail
root=$1; L=$root/lib/local
for t in a b c; do
  mkdir -p "$L/templates/$t" "$L/fragments/$t"
  printf '# %s\n' "$t" > "$L/fragments/$t/$t.md"
  printf '[[entry]]\nfragment = "%s/%s.md"\ntarget = "%s.md"\n' "$t" "$t" "$t" > "$L/templates/$t/template.toml"
done
mkdir -p "$L/templates/clash"
printf '[[entry]]\nfragment = "rust/CLAUDE.md"\ntarget = "CLAUDE.md"\n' > "$L/templates/clash/template.toml"
mkdir -p "$L/templates/desc" "$L/templates/hdesc"
cat > "$L/templates/desc/template.toml" <<'T'
# keep me
[template]
description = """
# Rules for desc

Some *emphasis* and a [link](https://example.com).

- one
- two
"""

[[entry]]
fragment = "a/a.md"
target = "a.md"
T
cat > "$L/templates/hdesc/template.toml" <<'T'
[template]
description = """
# Hostile

<script>window.__pwn=1</script>
<img src=x onerror="window.__pwn=2">
[js](javascript:window.__pwn=3) ![pic](https://evil.example/p.png)
hidden: a\u202Eb\u200Bc
"""

[[entry]]
fragment = "a/a.md"
target = "a.md"
T
git -C "$root/lib" add -A >/dev/null; git -C "$root/lib" -c user.name=t -c user.email=t@t commit -qm m2
