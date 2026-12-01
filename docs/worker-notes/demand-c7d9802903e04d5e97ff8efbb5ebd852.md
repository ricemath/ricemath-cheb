Task CHEB-FN-DOCS-1. Add # Usage / # Errors / # Examples / # See also to 14 public fns in 7 modules.
Doc comments only; facts from code, spec/*.yaml, PLAN.md. Then cargo test --doc, cargo doc, gate.
- t0: read AGENTS.md, PLAN.md, gate.sh. Next: read sources and specs.
- Docs added to all 14 functions (doc comments only) and committed.
- gate.sh: fixtures, specs, fmt, clippy, lint pass; stops at C lint (clang-tidy errors in capi/, files not changed here).
- Run one by one: cargo test (24 crate doctests pass), no-default-features test, validation report cmp: pass.
- Not run: cargo doc (the session asked for approval), and the gate steps after C lint (no_std target, C, wasm).
- Last: end of work. Intra-doc link targets were checked by reading lib.rs exports only.
