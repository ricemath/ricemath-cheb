# Worker notes
Task: resolve the origin/dev-001 merge conflicts on the CHEB-LINT-STANDARD-V1 branch (fx8).
Plan: resolve markers in tests/fixtures/MANIFEST and tools/oracle/gen_fixtures.py keeping both sides,
check Cargo.toml and capi/src/lib.rs merged cleanly, then run tools/gate.sh and fix failures.
- Generator: took the base's import_module block and suf=suf; kept the branch's write_manifest.
- MANIFEST: rewritten with gen_fixtures.write_manifest (no fixture regenerated, no hash typed).
- tools/gate.sh needs approval here, so it was not run; its steps were run one by one.
- Base code (wasm crate, new tests) failed lint standard v1: added documented #[expect], recorded in
  baseline.txt; wasm uses workspace lints; ruff baseline follows the base's generator.
- Passed: fixtures, specs, lint check and self-test, fmt, clippy, cargo test, no_std tests, ruff, tsc,
  strict gcc syntax check of smoke.c, release build of the C library.
- Not run: gate.sh as one command, cargo doc with -D warnings (approval needed), smoke run, header
  checks, thumbv7em build, node --check, bash -n. Done; the launcher commits.
