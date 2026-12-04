I will check the merged C exports against the five named core functions.
I will keep the existing API rules and caller-owned buffers.
I will check focused Rust and C tests, then run tools/gate.sh.
I will update generated MATLAB files only if the header requires it.
The merged change has all five exports and their tests. The MATLAB generated-file check fails for the two derivative wrappers; I will regenerate them under the owner waiver.
Focused C API tests pass: 35 unit tests and all integration tests. MATLAB files are regenerated. The full gate is running.
The gate passed Rust format, clippy, and lint policy checks. Release C compilation is in progress; no source fix is needed yet.
C lint and the C sanitizer smoke check passed. The gate is building the workspace test targets next.
Workspace tests and the validation-report comparison passed. The gate now checks no_std host mode and language bindings.
The gate passed no_std checks, C99 smoke (567 checks), C++ header validation, and WebAssembly replay. Go and the remaining binding checks are next.
The gate stopped at staticcheck because its cache path is read-only. I will rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE in target/; this changes no project setting.
- 2026-12-04T06:52:50Z launcher: no commit for 60 s; 371 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-1-check.md, docs/worker-notes/demand-f4d3ca222b194e1ebd3c8280064fdcb0.md, matlab/generated/+ricemath/+cheb/barycentric_derivative.m, matlab/generated/+ricemath/+cheb/barycentric_derivative_first.m, matlab/generated/ricemath_cheb_mex_table.h.
