# Cut the commit in the draft pin refusal
Proposed by: problem-solver, task `REQ-010-7A-commit-pin-one-route` fix round 1.

Cut the commit in the draft-reading refusal "draft template `<t>` has a pin that is refused: commit `<c>` is not a commit id …" (stderr and the API's `draft-unreadable` message). Why: a draft pin of 100 KB is echoed whole, a 100,183-byte line, in 0.8.0 and on this branch alike, where `CommitPinRefusal` cuts at 64 (network-security rule 3). Found by probe2 case 13/14.

Main: possible defect (a refusal echoes outside input whole; in 0.8.0 too); changes words, so for the owner with the class B questions.
