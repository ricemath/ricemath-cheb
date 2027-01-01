I will read the verification findings and reproduce the retained package test failure.
I will fix repository artifact tests so they handle the published package layout.
I will preserve the existing criteria and run focused Rust tests and affected generator checks.
The full gate is reserved for the factory under this session's rules.
The checklist parser includes a later Markdown section in its last criteria block. Two report tests also lack the folder-absence guard used by the disposition test. I will add focused parser regression cases before the repair.
The existing checklist test reproduces the reported criteria-count failure. mw-test cannot run Rust here: it selects zero files and passes the unsupported --collect-only flag to cargo. I will use focused cargo commands directly.
The new parser regression failed before the fix. After the fix, all 53 sverif tests and all nine finding tests pass. The two report readers now skip only when the docs/sverif folder is absent; present folders still require their files.
Number-form, keep, MEX generator checks and clippy pass. Rustfmt found one layout change, which is fixed. The first isolated-package invocation could not locate nice in the reduced PATH; I moved nice before the PATH restriction and reran it.
A package under target is detected as part of the parent workspace. I reran the focused package check in the temporary folder required by the gate. The unpacked crate passes 62 tests with python3, node and git unavailable; the same targets are being checked without docs/sverif.
