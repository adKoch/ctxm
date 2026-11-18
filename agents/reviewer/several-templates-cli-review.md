# Reviewing CLI work on projects with several templates (TSK-156, 2026-11-18)

- `ctxm update` passes the first template to `plan_update`; the core moves all. Porcelain `plan` names the first,
  `applied`/`up-to-date` come once per template. Check porcelain record kinds keep their fields (ADR-014).
- `ctxm unapply --template` with others left goes to `unapply/taking_out.rs` (library opened at `pin_after`),
  otherwise the 0.6 `plan_unapply` path. Plain `unapply` with several templates is refused until TSK-168.
- After TSK-156, `porcelain::up_to_date`'s conflicted-paths argument is only fed an empty iterator in product code.
- Quick scope check for amended scenarios: grep the e2e file for the refusal text the amendment asks for; the
  worker's exception may predate the amendment and leave it untested.
