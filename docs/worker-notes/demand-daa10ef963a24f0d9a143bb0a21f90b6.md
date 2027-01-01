Fix the reported Python type and refurb findings in the C number-form generator.
Keep existing generated C forms and public signatures unchanged.
Run the generator checks and focused lint and C form tests; leave the full gate to the factory.
The index is empty. Direct source review found dictionary expansion obscured subprocess.run argument types.
Replaced the options dictionary with a shared command list and used tuple iteration to address FURB109.
All 24 focused C number-form tests passed. Pyright reports zero errors; refurb reports no findings.
Ruff rejected a shared command variable with S603. Use explicit rustfmt argument lists in both calls.
Typed the shared subprocess options with TypedDict. This preserves the checked formatter command and fixes Pyright without lint exceptions.
C fixture replay passed all 11 tests. Workspace clippy passed with warnings denied. The mw-test wrapper selected no C tests; direct focused Cargo runs passed.
Final checks passed: Pyright, refurb, Ruff check and format, generated C and Rust form checks, lint checker self-test, cargo fmt, and workspace clippy.
No generated output changed. All reported post-check findings are fixed. Full gate remains for factory validation, as instructed.
The corrected mw-test command targets ricemath-cheb-capi explicitly and runs only the three selected test files.
