# ctxm

`ctxm` is a local-first library of reusable, combinable project files — agent instructions, coding rules, configs, scripts, or any text file — applied to projects with format-aware merging (Markdown, TOML, JSON, line-merge, replace), per-project history, and 3-way updates. A single static binary provides both the CLI and an embedded local Web UI.

Part of a three-repo workflow set: **`ctxm`** (this repo) · [`ctxm-templates`](https://github.com/adKoch/ctxm-templates) (public template & preset library) · [`itil-mngr`](https://github.com/adKoch/itil-mngr) (local ITSM CLI for AI-assisted workflows).

## Key capabilities

- **Composable templates & multi-template projects:** Combine fragments and link templates together, apply multiple templates to one project, and layer project-specific files on top via drafts.
- **Format-aware merging & 3-way updates:** Merge Markdown sections, TOML tables, JSON documents, line-oriented files, or whole-file replacements while preserving your local edits across updates (with conflict markers and `ctxm resolve` when edits overlap).
- **Variable-rendered target paths & composable presets:** Declare `format = 2` manifests with variable-rendered target paths (`target = "{{ agent_dir }}/rules.md"`) and compose reusable variable presets (`-p claude,strict`).
- **Multiple instances of one template per repo:** Apply the same template more than once in a single project differentiated by presets — for example, Claude Code and Antigravity configurations side by side — with scoped per-instance variables and shared-target merging.
- **Local-first & offline:** Ships as a single statically linked binary with libgit2 and the Svelte Web UI (`ctxm serve`) embedded. No runtime dependencies, no daemon, and no cloud account required.

![ctxm local Web UI showing a template library](docs/images/web-ui-library.png)

## Install

### Prebuilt static Linux binaries (GitHub Releases)

Download the archive for your architecture (`x86_64` or `aarch64`) and `SHA256SUMS` from [GitHub Releases](https://github.com/adKoch/ctxm/releases):

```sh
sha256sum -c --ignore-missing SHA256SUMS
tar -xzf ctxm-0.9.0-x86_64-linux.tar.gz
install -Dm755 ctxm-0.9.0-x86_64-linux/ctxm ~/.local/bin/ctxm
```

Each release also includes `LICENSE`, `THIRD-PARTY-NOTICES`, and the complete corresponding source archive (`ctxm-<version>-source.tar.gz`).

### Nix

Run without installing:

```sh
nix run github:adKoch/ctxm -- --help
```

Or install into your Nix profile:

```sh
nix profile add github:adKoch/ctxm
```

### From source (requires Nix)

Clone the repository and install the static binary into `~/.local/bin` (or pass a custom directory):

```sh
git clone https://github.com/adKoch/ctxm.git
cd ctxm
scripts/install.sh
```

## Quickstart

Create a local library, define a small template with presets, apply it to a project, and inspect it in the CLI and Web UI:

```sh
# 1. Initialize a local library
export CTXM_LIBRARY="$HOME/ctxm-library"
ctxm library init

# 2. Add a fragment and a format-2 template with presets
mkdir -p "$CTXM_LIBRARY/local/fragments/guide" "$CTXM_LIBRARY/local/templates/guide"

cat > "$CTXM_LIBRARY/local/fragments/guide/rules.md" <<'EOF'
# Project Rules ({{ tool }})

- Run tests before committing.
EOF

cat > "$CTXM_LIBRARY/local/templates/guide/template.toml" <<'EOF'
[template]
format = 2
description = "Shared agent rules"

[variables]
tool = "Claude Code"
target_file = "CLAUDE.md"

[presets.claude]
tool = "Claude Code"
target_file = "CLAUDE.md"

[presets.antigravity]
tool = "Antigravity"
target_file = "GEMINI.md"

[[entry]]
fragment = "guide/rules.md"
target = "{{ target_file }}"
merge-type = "markdown-merge"
render = true
EOF

git -C "$CTXM_LIBRARY" add -A
git -C "$CTXM_LIBRARY" commit -m "Add guide template"
ctxm template release guide 1.0

# 3. Apply one or more preset instances to a project
mkdir -p /tmp/my-project && cd /tmp/my-project
ctxm apply guide -p claude
ctxm apply guide -p antigravity

# 4. Check status and pull library updates while keeping local edits
ctxm status
ctxm update

# 5. Open the local Web UI (prints a loopback URL with a per-run token)
ctxm serve
```

## Repository map

- `crates/` — Rust workspace (`core`, `cli`, `server`, and shared libraries).
- `web/` — Embedded Svelte Web UI (`ctxm serve`).
- `nix/` & `flake.nix` — Pinned toolchain, static musl builds, and dev shells.
- `scripts/` — Format, check, audit, notices, install, and release scripts.
- `docs/` — CLI reference, Web UI guide, packaging, release, and OpenAPI contract.
- `GEMINI.md`, `.gemini/`, `.ctxm/`, `wiki/`, `records/`, `ctxm/` — Live dogfooded AI workflow managed by `ctxm` using [`ctxm-templates`](https://github.com/adKoch/ctxm-templates).

## Documentation

- [CLI reference](docs/cli.md) — commands, flags, exit codes, and `--porcelain` format
- [Web UI guide](docs/web-ui.md) — screens, navigation, and keyboard shortcuts
- [Packaging](docs/packaging.md) — static binary details, third-party notices, and LGPL source archive
- [Releases](docs/release.md) — local release preparation and GitHub Actions workflow
- [Development setup](docs/setup.md) — Nix dev shells and build requirements
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## Discussions & issues

- **Questions, workflow showcases & ideas:** [GitHub Discussions](https://github.com/adKoch/ctxm/discussions)
- **Bug reports & feature requests:** [GitHub Issues](https://github.com/adKoch/ctxm/issues)

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
