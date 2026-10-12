# update --all and the registry (TSK-016 review, 2026-10-12)

- The registry file is the CLI's (`crates/cli/src/registry.rs`), the model pure in `crates/core/src/registry/`.
  E2e runs isolate it through HOME (`env_clear` in `apply_sandbox.rs`), so it never reaches the owner's data.
- `update --all` changes the process directory per project (`set_current_dir`); anything resolved from the
  current directory must be resolved before the loop (library, registry path). Check that in later changes.
- The git warning (`update/working_tree.rs`) ignores untracked files; a project whose ctxm files were never
  committed gets no warning. The pathspec is a glob unless `disable_pathspec_match` is set.
- Since TSK-016 `apply` needs a registry location: no HOME and no absolute XDG_DATA_HOME refuses the apply.
