# Lint the bash stand-ins without .sh
Proposed by: foundation-worker, task REQ-012-2E-budget-tests (2026-11-22)

Proposed: `scripts/lint.sh` also runs shellcheck on the bash stand-ins without `.sh` (`scripts/**/tests/standins/*`); today only a hand run covers them (mine pass).

Also proposed by the inspector on 2E r1 (2026-11-22): 2H's shellcheck step also takes the extension-less bash stand-ins (`scripts/lib/tests/standins/*`, and the bash ones in `scripts/audit/tests/standins/`), because today no lint step reads them and 2H's planned globs (`scripts/**/*.sh`, the Node stand-ins) miss them.
