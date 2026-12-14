# Changelog

## 0.9.0

- **Variable-rendered target paths (`format = 2` manifests):** Template entries can render `entry.target` with template variables, with path-safety validation at render time.
- **Composable presets:** Define reusable variable presets in the library and inside individual templates, and compose them when applying templates.
- **Multiple template instances:** Apply the same template multiple times to one project differentiated by presets, with scoped per-instance variables and shared-target deduplication and merging.
- **Lock v9 & Draft v3:** Project locks record `ctxm_version` alongside per-instance state; drafts upgrade to v3 for preset-differentiated instances.
- **OpenAPI `0.8.0` & Web UI:** Updated HTTP API contract and Svelte Web UI with full support for presets, rendered targets, and multiple template instances.
- **GitHub Releases:** Automated static Linux releases (`x86_64` and native `aarch64`) with `LICENSE`, `THIRD-PARTY-NOTICES`, the LGPL 2.1 corresponding source archive, and `SHA256SUMS`.
