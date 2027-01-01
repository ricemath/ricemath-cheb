I will fix the two duplicate helper findings in the WASM number forms generator.
I will reuse existing helpers and keep generated bindings unchanged.
I will run focused generator, binding, and lint checks. The full gate belongs to the factory.
The baseline WASM generator check and all five number-form tests pass. I replaced both duplicate bodies with shared helper calls; next I will check output bytes and lints.
Both generators pass write and check modes with unchanged generated files. Focused Node tests, fixture replay, type checks, Rust formatting, clippy, and lint checks are running.
Final: both duplicate findings are fixed. Generator write/check modes, shared-writer missing/current/stale checks, five Node tests, type checks, 5711 equal-bit fixture calls, cargo fmt, workspace clippy, lint self-tests, and ruff pass. Generated bindings have no diff. The full gate is reserved for the factory.
