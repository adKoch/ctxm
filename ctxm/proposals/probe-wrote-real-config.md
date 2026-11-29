# A probe changed the owner's real ctxm config
Proposed by: main, found 2026-11-29 after installing 0.8.0 (from task `AD-REQ-009-A8-collector-0-8-lock`, its `probe2`).

The owner's `ctxm config library` named `ctxm/tmp/AD-REQ-009-A8-collector-0-8-lock/probe2/lib`, so `ctxm status` read a
probe's library. Probes must run with a throwaway `HOME`/`XDG_CONFIG_HOME`; something let one reach the real config.
Why: a guard (a probe helper that refuses the real config folder, or the dispatch wording) would stop it happening
again. Fixed by hand for now (owner's request, library moved to `~/projects/ctxm-templates`). For problem-solver.
