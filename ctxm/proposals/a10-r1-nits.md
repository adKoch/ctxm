# a10-r1-nits
Proposed by: inspector, task `AD-REQ-009-A10-counted-calls` (AD-A11 round 1, on f10ce94). Placed: AD-B7. Verbatim: `ctxm/tmp/AD-REQ-009-A10-counted-calls/inspection-r1.md`, findings 1-5.

**Findings**

1. `ctxm/agents-base/.claude/scripts/metrics/format.jq:43-44` (`is_call_id`, `is_record_id`) (nit)
   - Until now these patterns only made keys in memory. Now what they accept is committed in `counted.csv` and pushed.
   - `is_record_id` (`[0-9a-f][0-9a-f-]{0,63}`) is not a uuid shape. Any 1 to 64 hex digits fit, for example a 256-bit key written in hex.
   - Main's ruling accepted compaction ids as "uuids checked to their shape, carry no text". The check is wider than that. The exact uuid pattern already exists as `is_session_id`.
   - `is_call_id` accepts any base64url string up to 128 characters.
   - Without real message ids I cannot judge whether a narrower form (for example `msg_` + base62) would leave real transcripts out.

2. `tests/metrics/rollup/writing.test.sh:27-35, 47-62` (nit)
   - With three files now renamed, the stand-in stops the record's rename, not the last one. So `test_a_collection_interrupted_right_after_its_last_rename_puts_every_file_back` no longer tests what its name says.
   - `assert_old_files_kept` lists `counted.csv` but never compares its bytes, and it is the one file these two tests now interrupt.
   - `record.test.sh`'s interrupt test does cover the record's restore, on a project without plans.
   - The proposal placed in AD-B7 (`standins-stop-nth-rename`) covers the stopping, but not the missing comparison.

3. `tests/metrics/collector/copies.test.sh:17-30` (nit)
   - The three-session chain runs only in the given id order, although `transcripts_in_id_order` is right below it. The reversed order is shown only by the probe (`probes/chain.sh`).
   - Its "third collection adds nothing" check compares `tasks.csv` only. Rows added to `counted.csv` with no line would go unseen; `assert_nothing_added` in the same file checks both.

4. `docs/metrics-format.md:107-108` (nit)
   - "A session that ended before the start ends before any session that copied it after the start, so its calls are never written through a copy" reads as the opposite of the tested case. In `before-start-fork-resumed`, collected once, the fork's line is 7: the original's two calls from before the start (1 + 2) are written through the fork.
   - The sentence is literally true only because a resumed session no longer "ended before the start".
   - Main accepted the timing dependence "as written on the format page", but the page never says it plainly. It should say: when a session that ended before the start is resumed in place and no collection ran between its fork and the resume, what the fork copied is counted in the fork's line; otherwise it is passed over.

5. `tests/metrics/collector/sessions.test.sh:112-119` (nit)
   - The proof that the passed part is not looked at again is that the second collection's note count is 1. That 1 is the shape's run, which is noted every time; the part would make it 2.
   - Nothing in the test says so. A reader needs `probes/passed-part.sh` to see why 1 is the right number. One comment line would fix it.


Main's decision on nit 1: narrow `is_record_id` to the uuid shape (`is_session_id`), as main's ruling on AD-A10 assumed; keep `is_call_id` as it is until the real message-id form is known.
