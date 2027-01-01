I will fix the two duplicate helper findings in the WASM number forms generator.
I will reuse existing helpers and keep generated bindings unchanged.
I will run focused generator, binding, and lint checks. The full gate belongs to the factory.
The baseline WASM generator check and all five number-form tests pass. I replaced both duplicate bodies with shared helper calls; next I will check output bytes and lints.
