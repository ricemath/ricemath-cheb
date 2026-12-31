I will split the language gap list into one file for each language.
I will first add tests for strict reads, shorter writes, and independent merges.
I will compare every language and function pair before and after the move.
I will run the affected checks. The factory will run the full gate.
The current checker reads one shared file. I will keep its gap checks and add temporary-tree tests to its self-test.
I added seven Rust regression tests. They use temporary source trees and include a real Git merge. I started the failing-test run before changing the checker.
The old and new lists have the same 338 language/function pairs in 11 files. Six new regression tests pass; I will check the Git merge test and run formatting and lint checks next.
All seven regression tests passed, including the Git merge. The checker and its self-test pass. I fixed formatting and added tests for the conflict instructions and the existing exception checks.
The documentation and exception-check tests are in place. I am checking lint, source documentation, generated parts, and the final diff. The full gate remains assigned to the factory.
All nine tests pass. The focused gate checks pass except one Clippy suggestion, which I fixed. The mw-test wrapper did not run the Rust target correctly; the direct Cargo run did. I will confirm the final state.
Clippy now passes. A real --write left every gap file byte and modification time unchanged. A fresh comparison still shows exactly 338 pairs. I am finishing the C export check and final focused test run.
Final: all nine Rust tests pass in under two seconds. The checker, self-test, C export check, Clippy, rustfmt, Ruff, parts, basics, pages, user text, function docs, lint rules, and diff checks pass. All code is written. The factory must run the full gate, as this session forbids it.
