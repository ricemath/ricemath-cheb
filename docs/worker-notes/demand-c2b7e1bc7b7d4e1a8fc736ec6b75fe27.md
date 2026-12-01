# Worker notes
Task: resolve the origin/dev-001 merge conflicts on the CHEB-LINT-STANDARD-V1 branch (fx8).
Plan: resolve markers in tests/fixtures/MANIFEST and tools/oracle/gen_fixtures.py keeping both sides,
check Cargo.toml and capi/src/lib.rs merged cleanly, then run tools/gate.sh and fix failures.
