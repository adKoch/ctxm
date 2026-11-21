# 2026-11-21: can the setup learn from a sighting on its own?

## The owner
"Is our librarian setup possible to enable such problem: An agent encounters that multiple sessions in parallel start
running pkill on eachothers sessions. They find out and report the sighting. Is current setup able to learn from this
and try to avoid it without external help?"

## main's answer (a reading of the setup, nothing changed)
- The lesson already exists as `.claude/rules/ctxm-project.md` rule 4 (stop only your own processes, by PID, never
  `pkill`/`killall`), but that file loads only for the paths in its front matter (code, tests, scripts), so an agent
  probing from the shell may never see it.
- Agents have two report slots, `Docs:` and `Proposed:`; neither is meant for a sighting.
- A sighting can reach the wiki as description through the librarian; it becomes a rule, or a change to a rule or role
  file, only through the owner. So the loop closes only with the owner, by design.
- Open question to the owner: whether to change any of this.

## Owner, 2026-11-21
"Draft request set" → REQ-013 (draft): `ctxm/requests/REQ-013-learning-from-sightings/request.md`.

## Owner, 2026-11-21 (after the doc map)
"I didn't mean to stop specifically this situation. I was wondering whether we could actually develop an improvement
to our methodlogy which could in general be able to handle those problems"

main: REQ-013 rewritten as a general learning loop for any problem an agent meets while working; the pkill case is
kept only as the worked example. Librarian map re-run on the changes.

## Owner, 2026-11-21 (after the re-map)
"let's add it for potential changes for after current release is done so that it could be put into new librarian
version"

main: REQ-013 parked as a candidate for after release 0.8, aimed at the template library (a new librarian version).
Not approved; its questions stay open until it is taken up.
