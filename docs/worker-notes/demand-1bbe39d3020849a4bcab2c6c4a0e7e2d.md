Plan: fix clippy errors in tests/ada_coverage.rs (useless vec, contains vs iter().any) flagged by review; keep EXCEPTIONS; run cargo test for ada_coverage and clippy only.
Fixed clippy (contains, array instead of vec). ada_coverage tests pass (2/2), clippy -D warnings clean on that test. Committing. Full gate not run (time budget).
