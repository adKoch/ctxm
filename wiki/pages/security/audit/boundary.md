---
covers: [scripts/audit.sh, scripts/update-advisories.sh, scripts/audit/**, scripts/lib/advisories.sh, flake.lock]
reviewed: 2026-11-22
---
# The audit's boundary

What the dependency audit and its refresh take from outside, and how each abuse case is answered.

Advisory records (two remote repositories) and the two locks come from outside. The script and the hashes in
`flake.lock` decide (`../../architecture/toolchain/shells.md`).

| Abuse case | Answer | Where |
|---|---|---|
| Data other than `flake.lock` pins: a shell entered before a refresh, variables set by hand to other values | refused | `require_shell_of_this_lock` asks the flake, offline |
| Missing, empty or cut data | refused | the controls, `require_control_found` |
| A tool that failed, an unreadable report, a lock that is missing or lists no package, an exit code and a report that disagree | refused | `answer.mjs`, `findings.mjs`, `write_findings` |
| Findings counted that do not match the agreed answer (the reading stopped, its output cut) | refused | `count_agreed_findings` |
| Two audits in one checkout | each in its own folder | `prepare_work_dir` |
| A configuration that ignores an advisory, sets a severity threshold or filters by target | not read; a report naming one is refused | `prepare_work_dir`, `run_tool`, `crateFindings` |
| Control sequences or line breaks in advisory text | escaped, cut at 200 characters | `escapeField` in `findings.mjs` |
| A fetch | never in the audit: `--no-fetch`, `--offline`, the yanked check off | `scan_crates`, `scan_npm` |
| A refresh that reached no upstream, or whose new lock does not pin the upstream's answer (Nix answers a GitHub input from its saved copy, exit 0) | refused, `flake.lock` unchanged | `read_upstream_heads`, `require_upstream_heads` |
| Git configuration, a URL rewrite, SSH, a credential helper, a proxy variable or redirects reaching the refresh's question to the upstream | not read: empty environment, empty home, a folder in no repository, HTTPS only, no redirects | `ask_upstream_head` |

A refusal is exit 1 with one `error:` line; tool output stays in the run's folder. Saved tests in
`scripts/audit/tests/` (`../../testing/tests-and-tags.md`) cover the escaping, the readers' refusals, the
agreement rule and both scripts' rules, on stand-ins reading configuration as the real tools do.

Auditing a changed `web/package-lock.json` first rebuilds the shell's web packages at shell entry, which may fetch;
the audit itself never does.
