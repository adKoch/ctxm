# advisories-unused-lib-argument
Proposed by: inspector, task `REQ-012-2G-audit-followups` (inspection r1, 2026-11-27).

Proposed: remove the now-unused `lib` argument of `nix/advisories.nix` together with `inherit lib` in `flake.nix:47`,
and the "`lib`" cell of `default-shell-check.md`'s table, because nothing in the file reads it since `pinnedDay` went;
it needs `flake.nix`, outside 2G's scope, and changes no behaviour.
