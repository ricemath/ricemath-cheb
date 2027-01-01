Inspect the existing C number forms and the number-form register.
Add generated forms and tests only where the register permits them.
Check dependent language generators for new C types and names.
Run focused tests and lint steps; the factory runs the full gate.
The C header already has all f32 forms. Added failing coverage and checked-input tests. Generate ratio and i64 exports with caller scratch; exclude the adaptive callback form with a page reason.
