# Worker notes demand-dff26a4fcc5d4ea0a53fe053429adb5d

- Plan: add Ada functions barycentric_eval and barycentric_eval_first (native Ada, from src/barycentric.rs).
- Tests first: compare with reference data at Rust test tolerance; one invalid input test.
- Coverage test for ada/ reading capi/include/ricemath_cheb.h.
- Docs: ada user page, docs/pages/functions.md, CHANGELOG line.
- Run only focused tests and the gate steps for changed files (not the whole gate).
- Found: Ada already has Barycentric_Eval and _First (ada/src/ricemath_cheb-barycentric.ads, test_bary_u). Adding tests/ada_coverage.rs header coverage test; next run it.
- Coverage test: aliases + from_fn exception added. Still missing in Ada: minimax, minimax_weighted, minimax_work_len (not in ada/, no reason). Decided: report PARTIAL, not fake reasons.
- Last: committing tests/ada_coverage.rs. Ada open: minimax, minimax_weighted, minimax_work_len. Result PARTIAL.
