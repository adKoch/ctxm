# Own layer: a held file and the later unapply (TSK-169 review, 2026-11-18)

- When every template is unapplied, `plan_unapply` reads the own layer only when the request leaves no template
  (`UnapplyRequest::leaves_no_template`: `Everything`, or `Template` of the only one). `File(path)` and
  `TakeOriginal(path)` get `OwnParts::none()`.
- So a file held during "everything out" (deleted, or edited into a conflict) keeps its own fragment in
  `own.toml`, but the 0.6 finishing hint points to `ctxm unapply <file>` / `--take-original`, which restore the
  bare original (own part gone from the file) and never call `compose_own_layer`: lock gone, `.ctxm/own.toml` and
  `.ctxm/own/<target>` left behind. Check this path whenever unapply or the own layer changes.
- `.ctxm/` empty folders are pruned by the filesystem adapter (`project-fs/src/folders.rs`, `remove_emptied`), so
  a core test on `MemoryProject` showing no `.ctxm/` paths is enough for "`.ctxm/` is gone".
