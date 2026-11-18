# Lock format 5: wiki lines left at version 4 (TSK-152 review, 2026-11-18)

- `wiki/pages/testing/probes/cli-binary-probes/more-probes.md:21` — the "Managed project by hand" recipe still says
  `version = 4` and `[[files]] path/template/...`. Still readable (format 4 is read), but the recipe no longer
  shows what ctxm writes (`version = 5`, `templates = [...]`). Outside TSK-152's scope.
- `wiki/pages/core/history/created-folders.md:33` and `wiki/pages/testing/probes/history/unapply-probes.md:22`
  mention version 4 in a historical sense (when `folders` was added); correct as they are.
