# Test plan 0.7 (final testing)
1. Scope review (done): three tests dropped, see the test report.
2. scripts/check.sh (build, lint, 1492 Rust tests incl. e2e, web, wiki, api, notices).
3. tests/e2e/release/scenarios.sh and journey.sh against `nix build .#ctxm`.
4. Manual journey with the nix binary: draft of two templates and an own file, apply by plan id, status, serve + API
   draft preview, unapply everything (nothing of ctxm left, own text plain).
No benchmarks exist in the repository.
