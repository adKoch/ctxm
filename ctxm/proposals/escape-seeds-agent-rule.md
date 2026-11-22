# Agent rule: write escape seeds from code points
Proposed by: standard-worker, task REQ-012-2F-default-shell-check (2026-11-22)

Proposed: a tool input that contains `\uXXXX` text becomes the raw character in the file (seen with the Bash tool's heredoc). Add a line to the agent rules telling agents to write such seeds from code points, not as typed escapes; the owner's "never write escape characters through a tool input" rule covers the cause but not this form.
