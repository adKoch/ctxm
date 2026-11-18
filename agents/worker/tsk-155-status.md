# TSK-155 status
- Branch task/TSK-155-unapply-one. Design: unapply::plan_unapplying -> Unapplying::{Last(UnapplyPlan), Replanned(UpdatePlan)}.
- update: Whole gets give_back: Option<GiveBack> (fn ptr), files.rs leave(); plan.rs taking_out: keep held templates, freed folders, id retag.
- unapply/given_back.rs maps file::unapply -> update FileUpdate.
- Done: core + tests (unapply/tests/taking_out*), wiki, proposed taken-out-section-next-to-owners-edit.md; check.sh passes. Submitted.
