# The dependency audit

`scripts/audit.sh` and `scripts/update-advisories.sh` (the other scripts: `docs/scripts.md`).

`scripts/audit.sh` is run at every review and at the milestone and final tests, not by `scripts/check.sh`: a
known-vulnerable dependency blocks a merge (`.claude/rules/network-security.md` rule 12). It enters the flake's
`audit` shell before the time budget starts. Entering it downloads the advisory data (about 800 MB) when the store
lacks it: the first time, after a garbage collection, and after a refresh made on another machine. After a change to
`web/package-lock.json` the entry also rebuilds the web packages, which may fetch new ones; without a network that
entry fails with Nix's own error, never with a pass.

```
advisory data: crates 2026-11-18 (RustSec), npm 2026-11-20 (GitHub): the newest advisory's date in each
control: the crates data finds time 0.1.43 RUSTSEC-2020-0071
control: the npm data finds lodash 4.17.20 GHSA-35jh-r3h4-6jhm
Cargo.lock: vulnerable libz-sys 1.1.29 RUSTSEC-2026-0544 "libs-sys: heap buffer overflow"
Cargo.lock: warning unsound tokio 1.53.2 RUSTSEC-2026-0386 "`AsyncFd::new` and related constructors violate I/O safety"
Cargo.lock: known vulnerabilities: 1
web/package-lock.json: known vulnerabilities: 0
error: the locked dependencies have known vulnerabilities (1, listed above); one blocks a merge, and changing a dependency is the owner's decision
```

- **What it reads.** `Cargo.lock` with `cargo-audit` against RustSec's advisories, and `web/package-lock.json`
  (development packages too) with `osv-scanner` against GitHub's advisories for npm. Both are the copies `flake.lock`
  pins: the audit never fetches, and gives the same answer without a network.
- **The dates** are the newest advisory's own in each database: the newest `date` of a RustSec advisory and the
  newest `modified` day of a GitHub record, read from the data the tools read, which the hash in `flake.lock`
  covers (the day the lock records for a commit is not covered, and is not printed). There is no age limit: read
  the dates, and refresh when they are old. A record whose date is missing, malformed or later than tomorrow is never
  taken as the newest; the audit says how many were left out and names the first:
  `advisory data: crates advisories without a usable date, never taken as the newest: 1; the first is RUSTSEC-2999-0001.md 2999-01-01`.
  Data without one usable date fails the audit.
- **A finding** is one line on stdout: the lock, `vulnerable`, the package, its version, the advisory and its title.
  A field that is not a plain word is quoted and escaped (`\n`, `\"`, `\\`, `\u{1b}`) and cut after 200 characters
  (`"…"...`), so advisory text cannot forge a line or reach the terminal as a control sequence.
- **A warning** (`warning <kind>`: `unsound`, `unmaintained`, `notice`) is an advisory that names no vulnerability. It
  is printed and does not fail the audit. Yanked crates are not checked: that asks crates.io.
- **Exit codes.** 0: no known vulnerability but the accepted ones. 1: a known vulnerability (the `error:` line
  counts them), an accepted advisory that matches no finding, a list that cannot be used, or no answer.
- **No answer is never a pass.** The audit fails (exit 1, one `error:` line on stderr) when
  - the shell holds other data or names other tools than `flake.lock` pins. A shell entered before a refresh is
    entered again before this check (`CTXM_FLAKE_HASH`, `docs/scripts.md`), so this covers values set by hand, the
    hash too: leave the shell and run again;
  - a control fails: each tool must first find a known advisory in a seeded lock (`scripts/audit/controls/`), so
    missing, empty or cut data cannot pass;
  - a tool fails, its report cannot be read or hides advisories by a setting, a lock is missing or lists no package,
    the tool's exit code and its report disagree, or the findings counted do not match that answer. The line names
    the log in the run's folder, `.cache/audit/run.*/`.
- **Configuration.** The tools run with an empty home, no environment but `PATH`, and their own configuration in
  the run's folder: an `audit.toml` or `osv-scanner.toml` of the repository or the home is not read, so none can
  ignore an advisory. The only way to accept one is the list below.
- **The tools are the flake's.** The audit shell names `cargo-audit` and `osv-scanner` by their paths in the store
  (`CTXM_CARGO_AUDIT`, `CTXM_OSV_SCANNER`), and the audit starts them by those paths, never by name: one earlier
  on `PATH` is never run. The shell check compares the four values (two tools, two databases) with what the flake
  gives, so variables set by hand run the flake's tools on the flake's data or are refused. `node` is still the
  first on `PATH`, which in the audit shell is its own.
- It writes only in a folder of its own under `.cache/audit/`, one per run, so two audits in one checkout do not
  meet. The folder is removed when the audit answered (found vulnerabilities or none) and kept after no answer, for
  the log its error line names; a later run removes kept folders older than the longest time budget (28 hours).
- Its rules (the isolation, the controls, the shell check, the no-answer refusals, the accepted list, the dates)
  have saved tests on stand-in tools in `scripts/audit/tests/`, run by `scripts/test.sh`; so do the refresh's
  refusals.

## Accepted advisories
`scripts/audit/accepted-advisories.jsonl` lists the advisories the audit accepts, one JSON object a line. It is
empty unless the owner decided otherwise, and changes only in a reviewed change. Its format, what an entry accepts
(one finding, never a warning or a control's advisory) and how to add one:
`wiki/pages/security/audit/accepted-advisories/`. What the audit prints for an accepted finding:

```
Cargo.lock: accepted libz-sys 1.1.29 RUSTSEC-2026-0544 "libs-sys: heap buffer overflow" reason "ctxm never inflates outside input"
Cargo.lock: known vulnerabilities: 0
no known vulnerability in the locked dependencies but the accepted ones (1, listed above)
```

- A list that cannot be used stops the audit before it audits (exit 1), naming the list and the line:
  `error: scripts/audit/accepted-advisories.jsonl:7: the entry has no reason; nothing was audited; …`. A list that
  is missing or cannot be read (no read permission) is refused the same way, with no line:
  `error: scripts/audit/accepted-advisories.jsonl: cannot be read; nothing was audited; …`. A list with CRLF line
  ends is read as one with LF ends: each line is split at the line feed, and the carriage return left at its end
  is white space to the JSON reader and to the test for an empty line. When the
  check of the list fails by itself, the line says so and blames no line:
  `error: scripts/audit/accepted-advisories.jsonl could not be checked: scripts/audit/check-accepted.mjs ended with 1 (…/accepted.log); nothing was audited; report the log`.
- An entry that matches no finding fails the audit (exit 1): `Cargo.lock: unmatched libz-sys 1.1.29
  RUSTSEC-2026-0544 line 7`, then one `error:` line; take it out in a reviewed change.

## Refreshing the advisory data
`scripts/update-advisories.sh` runs `nix flake update advisories-rustsec advisories-github` into a lock of its own in a
folder of the run under `.cache/update-advisories/`, based on a copy of `flake.lock` taken at its start; it builds the
audit shell from it, counts, runs the audit's two controls on the new data with the new shell's tools, and only then
renames the new lock from that folder over `flake.lock`, so nothing is staged outside `.cache/`. New data that lost a
control's advisory is refused there (`error: the new data fails the audit's controls: …; flake.lock is unchanged`)
instead of failing every audit after it. A checkout on another file system than its `.cache/`, or whose path holds
a `:`, is refused before anything is asked or downloaded.

A refresh that fails or is stopped leaves `flake.lock` as it was, and one that finds `flake.lock` changed since its
start (a checkout, a merge) refuses and leaves it as it is now: run it again. The run's folder is kept after a failure
or a `before:` line naming its log, and removed by a later run once older than 28 hours. Never refresh with a plain
`nix flake update`: it moves the tools too.

A refresh needs the network: Nix, when it cannot reach GitHub, warns `unable to download ... using cached version`,
answers with the commits it found in an earlier run and exits 0. So the refresh first asks each upstream for its newest
commit (`git ls-remote https://github.com/<owner>/<repo> HEAD`), and refuses (exit 1, one `error:` line, `flake.lock`
unchanged) when an upstream cannot be reached or the new lock does not pin those commits (Nix's cached answer, from no
network or GitHub's rate limit, or an upstream that moved meanwhile: run it again later). Without the network it never
prints new data nor that the data is already the newest. No git configuration of the checkout, the home, the system
or the caller, and no proxy variable, reaches git, so the refresh needs a direct connection to github.com (owner: no
proxy); a certificate git cannot check is refused as that (`error: the certificate of the upstream of … could not be
checked`), not as a missing network. How the question is kept clean: `wiki/pages/security/audit/refresh.md`.

```
before: crates 2026-11-18, 1550 advisories (RustSec); npm 2026-11-20, 8174 records (GitHub)
after:  crates 2026-11-21, 1556 advisories (RustSec); npm 2026-11-21, 8180 records (GitHub)
control: the crates data finds time 0.1.43 RUSTSEC-2020-0071
control: the npm data finds lodash 4.17.20 GHSA-35jh-r3h4-6jhm
flake.lock pins the new data; run scripts/audit.sh, then commit flake.lock as docs/audit.md says
```

- When: at the start of each release and before each release candidate.
- The dates are the newest advisory's own in each database, as the audit prints them. Compare the counts: no lower
  bound is set, so a sharp drop is the only sign of data that finds less. `before` is
  not counted when the data pinned now is no longer in the store (it is not fetched again for a count) or cannot be
  counted: the line is then `before: <why> (.cache/update-advisories/run.<id>/before.log)`, and that folder is kept
  for the log. New data that cannot be counted is not installed.
- The download (about 800 MB) counts in the time budget; on a slow connection give it more:
  `CTXM_BUDGET_SECONDS=1500 scripts/update-advisories.sh`.
- Then run `scripts/audit.sh` from a plain shell and commit `flake.lock` as a change of its own
  (`.claude/rules/nix.md` rule 3), unless the audit has a new finding on the new data. An accepted entry for it lands
  in the same commit as `flake.lock`: before that data it matches nothing and the audit fails. An upgrade that clears
  it lands first, by itself, and `flake.lock` after it as a change of its own; both commits pass
  (`wiki/pages/security/audit/accepted-advisories/adding.md`). Each refresh leaves the old data in the Nix store
  (3.3 GB) until a garbage collection.
