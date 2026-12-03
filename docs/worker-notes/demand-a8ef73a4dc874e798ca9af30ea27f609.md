Will add Python thread coverage, a checked example, and the user document.
Will keep binding code and fixtures unchanged, and use existing replay helpers.
Will run focused Python checks and the declared project gate.
Read project rules and replay helpers. The index has no code symbols; used direct reads after CodeGraph returned no match.
The gate has no Python test step; will run Python checks separately without changing the protected gate.
Added thread and example tests first. Initial collection fails because the C library is not built; building both native libraries next.
Example tests fail on missing documentation as expected. The example now uses integer power-series arithmetic so it needs only package and sys imports.
Wrote the full API document, captured example output from a run, and added the requested README, changelog, and row-table entries.
Completed API tables and captured the exact example output. Corrected shell quoting before the documentation generation.
