Plan: remove the 3 cfg_attr expects in tests/common, count clippy hits in examples target; keep what is too large with reasons.
Result: no exception removable without ~267 indexing/unwrap rewrites or evading clippy::panic (panic_any also flagged); NOLINT on docs.c include needs gate change. Nothing changed.
