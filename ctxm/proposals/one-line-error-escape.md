# one-line-error-escape
Proposed by: inspector, task `REQ-010-3F-library-status-core` (inspection r2, 2026-11-27).

Proposed: one escaping function in `paths.rs` for a multi-line error shown on one line (it escapes the backslash, then
writes line breaks as `\n`), to replace `warning.rs::on_one_line`, because CLI rule 5 asks for one escaping function
and 3I's porcelain will need the line to be unambiguous.
