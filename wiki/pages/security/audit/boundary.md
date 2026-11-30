---
covers: [scripts/audit.sh, scripts/update-advisories.sh, scripts/audit/**, scripts/lib/advisories*.sh, flake.lock]
reviewed: 2026-11-27
---
# The audit's boundary

What the dependency audit and its refresh take from outside, and how each abuse case is answered.

Advisory records (two remote repositories), the two locks and the accepted-advisory list come from outside. The script,
the controls, the hashes in `flake.lock` and the reviewed list decide (`../../architecture/toolchain/shells.md`).

| Abuse case | Answer | Where |
|---|---|---|
| Data or tools other than `flake.lock` pins: variables set by hand, the flake hash too (a shell entered before a refresh is entered again first) | refused | `require_shell_of_this_lock` asks the flake, offline |
| A `cargo-audit` or `osv-scanner` earlier on `PATH` than the shell's | never run: the tools are started by path | `run_tool`, `scan_crates`, `scan_npm` |
| Missing, empty or cut data | refused | the controls, `require_control_found` |
| A tool that failed, an unreadable report, a lock that is missing or lists no package, an exit code and a report that disagree | refused | `answer.mjs`, `findings.mjs`, `require_report_read` |
| Findings counted that do not match the agreed answer (the reading stopped, its output cut) | refused | `count_agreed_findings` |
| An accepted entry without a reason, with an undeclared field, malformed, repeated or naming a lock not scanned | refused before anything is audited, naming the list and the line | `check-accepted.mjs`, `accepted.mjs` |
| An entry for one package's advisory used for another package, version, lock or a case variant of the id; a control's advisory accepted | not accepted; the controls never read the list | `splitAccepted`, `require_controls_found` |
| An entry that matches no finding | fails the audit (Q-M7) | `splitAccepted`, `conclude` |
| A record dated in the future or malformed | never the printed date; counted and the first named | `advisory-dates.mjs` |
| Two audits in one checkout | each in its own folder | `prepare_work_dir` |
| A configuration that ignores an advisory, sets a severity threshold or filters by target | not read; a report naming one is refused | `prepare_tool_folders`, `run_tool`, `crateFindings` |
| Control sequences or line breaks in advisory text, a reason or a list's field | escaped, cut at 200 characters | `escapeField` in `findings.mjs` |
| A fetch | never in the audit: `--no-fetch`, `--offline`, the yanked check off | `scan_crates`, `scan_npm` |
| New data that lost a control's advisory | refused by the refresh, `flake.lock` unchanged | `require_controls_on_new_data` |
| A refresh stopped after the fetch | the old lock kept: the new one is renamed over it last | `replace_lock` |
| A refresh that reached no upstream, or whose new lock does not pin the upstream's answer (Nix answers a GitHub input from its saved copy, exit 0) | refused, `flake.lock` unchanged | `read_upstream_heads`, `require_upstream_heads` |
| Git configuration (checkout, home, system, caller), a URL rewrite, SSH, a credential prompt, a proxy, a certificate store of the caller's or redirects reaching the refresh's question | not read: empty environment, empty home, a folder in no repository, HTTPS only, no redirects | `ask_upstream_head` |
| A checkout path holding `:` (the ceiling would not hold) | refused before anything is asked | `require_ceiling_nameable` |

Saved tests in `scripts/audit/tests/` (`../../testing/script-tests/README.md`) cover each row but the two audits, on
stand-ins reading configuration as the real tools do; both scripts' tests also check that nothing outside `.cache/`
was written (and, after a successful refresh, only `flake.lock`).

Auditing a changed `web/package-lock.json` first rebuilds the shell's web packages at shell entry, which may fetch;
the audit itself never does.
