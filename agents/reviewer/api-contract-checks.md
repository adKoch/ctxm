# Reviewing the API contract (docs/api/openapi.yaml) — learned in TSK-017 review round 1

- To check that `scripts/check-api.sh` really fails, give it a broken copy as its argument (it takes a file path):
  rename `paths:`, point a `$ref` at a missing schema, or put a string in an integer example. All three exit 1.
- The contract names core functions per operation; grep each `fn <name>` in `crates/` (outside tests). In TSK-017,
  `Registry::projects(template)` needs a template name: the registry has no "all projects" listing, and its map is
  private, so `listProjects` needs a new core function.
- `plan_resolve` accepts a missing conflicted file (modify/delete conflict). A resolution that sends content for
  such a file creates it, so check that the review's change words cover `create`.
- The security rules (denylist, managed files only) have to be stated for each operation that returns content,
  diff lines included, not only for single-file operations.
- vacuum-go in the pinned nixpkgs: 0.26.5, MIT, 44.4 MiB, 4 store paths (`nix path-info -Sh`, `-r | wc -l`).
