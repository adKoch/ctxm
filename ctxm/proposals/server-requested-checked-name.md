# server-requested-checked-name

Proposed by: problem-solver, task REQ-010-4Kb-server-followups (fix r1).

Proposed: let `Requested.name` carry `CheckedName` and drop the repeated `check_name` in `checked_name` and `read_text` (finding 6). Why: three checks of one name. It needs a decision on whether reads at "now" may refuse what `CheckedName::parse` refuses.
