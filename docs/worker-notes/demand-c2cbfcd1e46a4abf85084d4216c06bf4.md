Implement CHEB-NUMBER-FORMS-WASM from the fixed work packet.
Read the rules and existing bindings. Use the number-form table to generate wrappers and types.
Add coverage and boundary tests. Keep plain binding behavior unchanged.
Run focused tests and lint steps. The session prohibits the full gate.
Confirmed the table and C ratio declarations exist. Added the first regression test before implementation; next generate suffix methods and types from the table.
Wrote the generator and checked conversions. Native f32 calls do the arithmetic; rounded ratio and integer forms reject unsafe bigint conversion. The first run needs the wasm build artifact.
