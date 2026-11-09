# Probing `template add <folder>` (TSK-109 review, 2026-11-09)
- clap parse errors exit 1 in ctxm, not 2 (`main.rs::report_usage`, ADR-014); a page claiming "clap (exit 2)" is wrong.
- Quick isolated sandbox: `env -i HOME=<tmp> PATH=/usr/bin:/bin CTXM_LIBRARY=<tmp>/lib GIT_AUTHOR_*/GIT_COMMITTER_* target/debug/ctxm`;
  `library init`, `template new base`, then add folders with a newline name, chmod 000 file, `.`/`./x/`/`x/../y`, a dangling link.
- `ctxm show` prints no CAN RUN CODE marks; only the add/apply output does.
