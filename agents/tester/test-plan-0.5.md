# Test plan 0.5 (main 2f7d7e0)

Ordered by risk. Browser and packaged-binary runs use the `nix build` output (`$S/result/bin/ctxm`), in `nix develop`.

| Run | What | Covers |
|---|---|---|
| C | `scripts/check.sh` (~1 min): build, lint, unit tests, golden vectors (json, toml), wiki, API, notices; includes `tests/e2e` (`cli_json_journey`, `cli_apply_json`, `cli_template_folder*`, `merge_type_refusals`, `merge_types`) | TSK-105..109, 111, 113..115, 117, 119..122 |
| P | Random-triple probes in release: TOML (`agents/worker/probes/toml-random-triple`, seeds 3, 7, 11 x 100,000), JSON (`agents/librarian/probes/json-random-triple`, seeds 5, 9 x 100,000) | TSK-113, 115, 119, 120, 122 (ADR-004 never silently clean) |
| W | `agents/tester/r05-web.mjs`: the editor in headless Chrome: merge types offered, save json-override, edit to json-merge, apply both, refused target, invalid fragment warning at apply | TSK-108 |
| L | `agents/tester/r05-cli.sh <ctxm>`: folder add (one commit, merge types, CAN RUN CODE, rerun refused, missing path), json-merge apply keeping layout, invalid JSON warning | TSK-105, 108, 109, 117 |
| I | `agents/tester/r05-install.sh`: `install.sh` into temporary folders (replace older, not on PATH, other ctxm earlier, link to installed ctxm, failing build with a stub `nix`); `nix run .# -- --version` | TSK-110, 116, 118 |
| K | `nix develop . --command agents/tester/r05-wiki.sh`: check-wiki on a temporary copy (missing summary, bold-led summary, heading under title) | TSK-111 |
| B | `agents/tester/run-r04.sh <scratch> <ctxm>`: the 0.2..0.4 browser set; `tests/e2e/release/journey.sh`, `scenarios.sh` | regressions of REQ-002..004 |

## Scope review
Deleted: `merge_types.rs::toml_merge_adds_missing_keys_and_the_files_values_win` and
`toml_override_lets_the_fragments_values_win_and_keeps_other_keys`. Both duplicated `toml.rs`
(`missing_keys_are_added_and_existing_values_kept`, `override_changes_only_the_marked_key`,
`a_real_cargo_toml_keeps_every_comment_and_blank_line` for the comment and trailing-comment checks), and the
TOML vectors in `tests/vectors/toml/` cover the merge types per case.
Extended (a gap the release opened): `every_handler()` and `every_handler_refuses_exactly_the_merge_types_outside_its_format`
now include `JsonHandler`/`json-merge`/`json-override`, so replace, skip-if-exists and the refusal matrix cover it.
Merged: none; the JSON e2e files sit at different layers (handler `merge_type_refusals`, CLI `cli_apply_json`,
`cli_json_journey`) and the vectors cover merge, update and unapply cases.
Sped up: none needed; the whole check takes about a minute.
Driver fix: `m1-ui.mjs` took Chrome 157's first Tab after `blur()` (it stops on the document, as it also does on the
0.4.0 binary) as a tab stop without a focus ring; it now drops that leading BODY stop.
