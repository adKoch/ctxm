# Main's decisions for release 0.8 (owner's delegation, 2026-11-27)
The owner: "do what you deem optimal for this release and later create a report on it. Do this instead of asking".
Each entry: the question, the decision, why, and where it is carried out. The report to the owner is written from this
file at the RC.

## Q-O19: RUSTSEC-2026-0592 in `url` 2.5.8 (newest advisory data)
- Before the delegation the owner answered "Accept with reason"; the draft showed a patched `url` 2.5.9 within git2's
  requirement, with nothing in ctxm calling the affected `Url::origin`.
- Decision: upgrade `url` to 2.5.9 (with `form_urlencoded` 1.2.3) in one change with the advisory refresh; no accepted
  entry.
- Why: the fix removes the finding instead of carrying an exception; the change is a patch version of a transitive
  dependency, the only behaviour it changes is in a function nothing calls; the accepted list stays empty.
- Carried out: `v0.8-url-upgrade` (problem-solver), then inspector ∥ reviewer.

## Q-O16: escaped defects and owner questions per plan, not per item (AD-B3)
- Decision: accept per plan.
- Why: the roll-up (AD-B1) counts them for the whole plan only; counting them per item needs sources the collector does
  not have; the per-item figures that exist (cost, rounds) are shown per item.
- Carried out: AD-B3 as it stands; its docs already say so.

## Q-O17: what the comparison puts side by side when plans and task names differ (AD-B3, blocking finding 4)
- Decision: every setup's plans stand side by side in one plan-figures table, one column per setup and plan, whatever
  the plans are named; items are matched by task name where they match, and an item no other column has is listed once
  in its own column (`none` elsewhere).
- Why: requirement 6 asks for setups side by side; later releases of one project and different projects never share
  plan or task names, so matching by name alone shows nothing side by side in the uses the set names.
- Carried out: AD-B3 fix round 2 (problem-solver, library), then the AD-B4 inspector.

## Q-O12: the collector's double count and lost calls across fork chains
- Decision: keep a record of counted calls by id beside `tasks.csv`, so a call is counted once and never lost.
- Why: a silent loss of calls makes the comparison wrong in a way no one can see; the record is the inspector's root
  fix and costs one small file in `ctxm/metrics/`.
- Carried out: an AD fix item after AD-B3 (library), planned by main with proposal `collector-tool-line` and Q-O13's
  task-form rule.

## Q-O15: raw hidden characters in the archive `agents/tester/`
- Decision: replace them by their visible escapes and let `scripts/check-hidden-characters.sh` read `agents/` and
  `records/` too.
- Why: runnable `.mjs` and `.sh` with raw bidi or zero-width characters are a hidden-code risk; "add nothing" is about
  new records, and an escape keeps the archive's meaning.
- Carried out: `v0.8-archive-hidden-characters` (problem-solver), after W2 frees the scripts area.

## Q-O10: the metrics fingerprint per template (open since milestone 1, blocks AD-A8 only)
- Main decides it after 4A, under the delegation, and records it here.
- `url` floor (`url >=2.5.9` as a direct dependency, proposed by the problem-solver): not taken. It would add a direct dependency edge only to hold a floor; the audit already fails if a later lock goes back to 2.5.8.
