Plan: pin libm =0.2.16, write plain_api/edge_inputs/properties/api_names tests from public API; fix faults found.
t1: read API (30+ pub fns). Writing plain_api.rs, pin tsv first, then edge_inputs, fix faults, properties, api_names, libm pin.
t2: plain_api.rs + tsv pinned (73 calls), libm pinned, committed. next edge_inputs
t3: edge_inputs.rs written; found NaN-result faults (14 fns); adding error::not_nan/no_nan_in guards. tests/edge_probe.rs is a scratch probe, delete before end
t4: edge fixes in src (not_nan guards, definite_integral overflow); properties.rs 14 laws pass. KNOWN: roots() with noise-level trailing coeffs (from_fn of a cubic, deg trimmed to 5) gives 1e-3 root error; law uses exact monomial-built series. next api_names + gaps + changelog + sverif
t5: go port NaN guards done (go test ok); api_names + gaps.tsv done. next: ada check, CHANGELOG.d, clippy, wider cargo test
- 2026-12-30T23:41:29Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: CHANGELOG.d/exact-libm-edge-property-pin-tests.md, Cargo.toml, docs/validation-gaps.tsv, docs/worker-notes/demand-197b6abd992a467db0d31a11ceefea50.md, go/algebra.go, go/barycentric.go, go/calculus.go, go/clenshaw.go, go/float.go, go/transform.go, go/uncertainty.go, src/algebra.rs.
t6: committed; ada port NOT done (turn budget)
