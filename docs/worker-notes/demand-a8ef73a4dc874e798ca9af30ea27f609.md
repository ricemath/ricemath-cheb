This attempt fixes the Python documentation and thread-test post-check findings.
I will keep the existing task scope and replace the two unsupported static attribute accesses.
I will apply the environment merge suggested by the lint finding.
I will run the focused checks and the project gate before handing back the files.
Reproduced both Pyright errors and the Refurb finding. The tests now inspect the runtime export list through vars and merge the subprocess environment with the union operator. The CodeGraph index has no matching source; direct reads supplied the test context.
Pyright and Refurb now pass. Ruff lint and formatting pass for all three task Python files with the repository config. A wider Python lint run also found existing issues in protected binding files. The complete Python test run and the project gate are in progress.
All three task tests pass in 4.09 seconds; the thread test takes 3.84 seconds. The complete Python suite reports 52 failures in unchanged part1, part2, and replay tests. The gate passes Rust, C, and WebAssembly checks, then fails because staticcheck cannot write its default cache. I will rerun with XDG_CACHE_HOME under the writable temporary directory.
