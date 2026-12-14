# One shared escaped() for the scripts, and refusal tests under a UTF-8 locale
Proposed by: problem-solver, task `REQ-012-7M-code-point-writer` (fix round 2).

Proposed: one shared `escaped` in `scripts/lib/common.sh` (`%q` under `LC_ALL=C`), used by the scripts listed above, each with a saved test that runs under `LC_ALL=C.UTF-8` and sends an RLO in a name. Why: today they print bidi controls raw in an agent's UTF-8 shell, and `check-hidden-characters.sh` does it for exactly the names it flags.

The scripts named: `scripts/check-hidden-characters.sh:84`, `scripts/lib/script-checks.sh:42`, `:85`, `scripts/lib/script-tests.sh:82`, `:104`, `scripts/lib/default-shell-closures.sh:31`.

Proposed: the saved refusal tests of other scripts should also run under `LC_ALL=C.UTF-8`, not with the locale unset. Why: with the locale unset the shell is in the C locale, where `%q` escapes everything, so a missing locale fix can never show.
