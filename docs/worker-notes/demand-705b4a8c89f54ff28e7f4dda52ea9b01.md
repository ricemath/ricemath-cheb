Add error-detail checks to the replay, callback, thread and C smoke tests.
Keep core code and fixture data unchanged.
Update the C example and document its actual output and detail rules.
Run focused C API tests and the full project gate.
Read core detail conversion and all C tests; added poisoned detail storage and core comparisons, null retries, and thread answer details.
Focused replay and callback tests pass; C smoke checks, example output line, and detail documentation are written. Next run lint and the full gate.
Gate found the replay function exceeded the existing line lint. Extracted detail comparison and simplified result checks without a lint exception.
Mutation artifact skips the detail write: both replay and callback tests fail as required. No core source was changed. Full gate runs after replay helper extraction.
Reviewed the diff against session base ab9fb14: only the seven task files and required worker notes changed; 34 added smoke lines. Rust lint and C lint pass; gate is compiling workspace tests.
Gate passed Rust tests, no_std tests, microcontroller build, C lint, 505 C smoke checks, and both C example output comparisons. Waiting for WebAssembly and Go gate steps.
Gate reached Go lint but staticcheck could not write its default cache outside the sandbox. Rerun the unchanged gate with XDG_CACHE_HOME under target/.
With the writable cache, Go lint and race tests pass. Final Go cross builds are in progress; all task checks and mutation checks pass.
Complete: full tools/gate.sh exited 0 with last line GATE GREEN using XDG_CACHE_HOME under target/. Protected source, header, fixture and WebAssembly paths remain unchanged. Launcher handles the commit.
