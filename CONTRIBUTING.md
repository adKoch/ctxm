# Contributing to ctxm

Thank you for your interest in contributing to `ctxm`.

- **Questions & workflow discussions:** [GitHub Discussions](https://github.com/adKoch/ctxm/discussions)
- **Bug reports & feature requests:** [GitHub Issues](https://github.com/adKoch/ctxm/issues)
- **Security vulnerabilities:** see [SECURITY.md](SECURITY.md) (do not open a public issue)

## Development environment

The toolchain (Rust, Node, Biome, ShellCheck, and build dependencies) is managed by Nix flakes. See [docs/setup.md](docs/setup.md) for full setup instructions.

```sh
nix develop
```

Every script in `scripts/` can also be run directly from a host shell — it enters the pinned Nix dev shell automatically.

## Checks before opening a pull request

Run the following scripts before submitting changes:

```sh
scripts/format.sh   # Format Rust, web UI, and script files
scripts/check.sh    # Build, lint, unit tests, API contract, notices, and shell checks
scripts/audit.sh    # Offline vulnerability audit of Rust and npm dependencies
```

Note that `scripts/audit.sh` uses the `.#audit` Nix shell, which downloads pinned advisory databases on first run (see [docs/setup.md](docs/setup.md)). If you add or update dependencies, regenerate `THIRD-PARTY-NOTICES` with `scripts/notices.sh`.

## Licensing

`ctxm` is licensed under the [Apache License, Version 2.0](LICENSE). Contributions are accepted under the same license.

Third-party license texts and notices for bundled dependencies (including libgit2, zlib, musl, Rust crates, and web UI packages) are tracked in [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES) and verified by `scripts/check-notices.sh`.
