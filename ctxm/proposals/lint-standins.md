# Lint the bash stand-ins without .sh
Proposed by: foundation-worker, task REQ-012-2E-budget-tests (2026-11-22)

Proposed: `scripts/lint.sh` also runs shellcheck on the bash stand-ins without `.sh` (`scripts/**/tests/standins/*`); today only a hand run covers them (mine pass).
