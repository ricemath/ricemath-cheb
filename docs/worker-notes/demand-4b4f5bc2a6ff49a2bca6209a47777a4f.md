I will split the language gap list into one file for each language.
I will first add tests for strict reads, shorter writes, and independent merges.
I will compare every language and function pair before and after the move.
I will run the affected checks. The factory will run the full gate.
The current checker reads one shared file. I will keep its gap checks and add temporary-tree tests to its self-test.
I added seven Rust regression tests. They use temporary source trees and include a real Git merge. I started the failing-test run before changing the checker.
