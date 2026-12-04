Implement Perl part 3 from the existing C API and Rust definitions.
Read the plan and binding layout, then write failing Perl tests first.
Add wrappers, callback error handling, and POD within the authorized file set.
Run focused Perl tests and the project gate; record any blockers here.
Confirmed five missing C exports. Wrote the first Perl test and proved that all 32 new names fail on the base.
Added five C export pairs and all sixteen Perl pairs; callback exceptions use call-local storage. Next: direct Rust bit capture and focused verification.
Captured expected bits with a direct Rust core program. Corrected test expectations for empty C reasons and callback argument positions.
Focused tests and Perl lint pass. Gate found Rust unsafe-block lint issues; split each boundary operation and added composition argument mapping.
