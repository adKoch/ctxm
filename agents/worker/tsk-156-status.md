# TSK-156 status
- Branch task/TSK-156-cli-update-unapply from 2d7e1965. Started.
- Plan: update all templates (planner Vec targets), shared conflict lines in update/review.rs, unapply --template via plan_unapplying; no-arg unapply on several: core has no plan -> refuse + Exception.
- Code + e2e (5 pass) + docs/cli.md done. Next: wiki pages, check.sh, commit, Exception for no-arg unapply of several.
- check.sh green; committing; returning Exception (input-required) for 'ctxm unapply' with several templates (no core plan).
- Review round 2/3: added e2e refusal test for plain unapply on several; nitpick 4 wraps; proposed porcelain-up-to-date-conflicted-unused.md.
