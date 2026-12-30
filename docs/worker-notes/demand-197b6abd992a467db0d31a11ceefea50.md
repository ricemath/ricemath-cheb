Plan: pin libm =0.2.16, write plain_api/edge_inputs/properties/api_names tests from public API; fix faults found.
t1: read API (30+ pub fns). Writing plain_api.rs, pin tsv first, then edge_inputs, fix faults, properties, api_names, libm pin.
t2: plain_api.rs + tsv pinned (73 calls), libm pinned, committed. next edge_inputs
t3: edge_inputs.rs written; found NaN-result faults (14 fns); adding error::not_nan/no_nan_in guards. tests/edge_probe.rs is a scratch probe, delete before end
