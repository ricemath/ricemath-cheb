Read the repository rules and the independent verification findings.
Repair each open item with focused tests or a documented repository limit.
Use only local sources. Do not change the task plan or run the full gate.
Run the checks for changed files and leave the full gate to the factory.
The report is stale: C and Node already have direct oracle checks. The fresh stream still covers five names. Added F5 regression tests before doc edits. mw-test cannot collect Rust tests (it passes --collect-only); use focused cargo commands.
F5 failed before the doc repair and now passes. The existing 52 Rust SVERIF tests pass. Added Python direct oracle assertions for the 16 original names; build and focused replay are next. PLAN.md is outside the packet scope, so F6 needs a correction note and an explicit scope reason.
C replay passed 11 tests. Python direct O checks passed for all 16 names in both precisions; split helpers to meet lint rules. Added exact point nesting, basis reflection, and callback order checks. Next verify fresh generator reproducibility and record each checklist disposition without claiming a grade.
The follow-up coverage regression fails before the ledger exists, as intended. Added separate NaN/infinity slot checks and interval field/subnormal tests. No numeric implementation has changed. Existing artifact tests require the historical report and task blocks to remain, so the new dispositions will precede them.
Correction: Interval has explicit endpoint branches. The attempted counterexample was wrong. Restored its original docs and now assert exact maps at adjacent endpoints in both types. No interval implementation or doc change remains.
Node replay passed 5711 calls. An endpoint-doc regression failed first; corrected the exact-arithmetic claim without changing the map. The fresh generator repeatedly rebuilt the union of fixture numbers; moved that invariant calculation outside the sample loop and will verify identical data rows.
