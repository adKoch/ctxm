# nul-separated-grep-findings
Proposed by: foundation-worker, task `REQ-012-7P-wiki-checks`.

Proposed: read grep's output NUL-separated in `list_missing_pages` and in `check-hidden-characters.sh`, because a file name with a newline splits a finding into garbled lines in both.
