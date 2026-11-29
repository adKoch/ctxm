# One quoting function for script error lines
Proposed by: inspector, task `REQ-012-7L-test-entry` r1.

One quoting function for names in the scripts' `error:` lines, with a fixed locale, used by `require_no_unnamed_test` and `refuse_unnamed_test`, because cli rule 5 asks for one function and `%q` follows the caller's locale; it changes an existing line (`script-tests.sh:81`) outside this item.
