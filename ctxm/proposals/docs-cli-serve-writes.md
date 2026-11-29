# docs-cli-serve-writes

Proposed by: inspector, task v0.8-doc-examples (inspection r3), with its two nits.

## Findings
Both in `/home/adam/projects/context-manager-wt/v0.8-doc-examples/docs/cli.md`.

1. **Line 406 (nit).** The `...` sits directly under the first `template add`'s output, where every other block uses it for more output of the same command.
   - That command printed nothing more (capture lines 17-19); here it stands for the whole second command and its output.
   - The intro's "(the second left out)" explains it, so the weight is low.
2. **Lines 131-139 against 173-174 (nit).** The page shows only the dry run of adding `python` ("nothing was written"), then says `python` was "updated to" 1.0 and is "applied".
   - The real apply that followed (capture lines 132-141) is said only at line 677: "Earlier, while `python` was applied at a commit".
   - A reader can piece it together; nothing contradicts.

Proposed: correct the `ctxm serve` sentence in `docs/cli.md` (worktree lines 630-631, main's 428-429), "The server writes only what the UI's review asks for: a composed template ... and a resolved conflict". Why: the server also saves an edited template, a new template and a description (`docs/api/openapi.yaml`: `saveTemplate`, `createTemplate`, `setTemplateDescription`; `docs/web-ui.md:109-138`), and the new line 410 on the same page now says the editor sets variables. The sentence is older than this item and unchanged by it.
