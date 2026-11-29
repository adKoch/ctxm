# incoming-checks-replaced-commit-pins

Proposed by: problem-solver, task REQ-010-4Kd-pin-refusals-name-template (fix r1).

Proposed: decide whether `getIncoming` (`update` of every template) should check the recorded commit pins it replaces. Today a hostile commit pin on every template is never opened and the preview answers 200; it writes nothing wrong, but the owner may want such a lock refused rather than silently moved off.
