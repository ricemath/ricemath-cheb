I will check the five language pages and their wording tests.
I will move build details into Technical notes and keep examples unchanged.
I will run the page checks and focused documentation tests.
I found no fixed wording in the tests or generators. I moved the page text and kept code blocks unchanged.
The page check and its self-test pass. The Python readme test fixes the section list, so I updated that list and its public-text scope.
The C page tests pass (2 tests). Python examples and section-order checks pass; the pre-existing API section test lacks nine fast and uncertainty sections.
The criteria 1 to 4 check passes for all five pages against the exact base. It checks prose, headings, footers, code blocks, table rows, and inline names.
The shell git shim shortens output, so the preservation check uses /usr/bin/git show for exact base bytes.
The existing Python API-section test fails on the base too. This row does not add the nine missing function sections.
Final validation: all five pages pass criteria 1 to 4 against bfff3b13914a572e04cee6e7d9bbd6c132e6392e. Code blocks, table rows, inline names, Languages lines, release notes, and unavailable-function lines remain.
python3 -I tools/check_pages.py prints check_pages: ok; its --self-test also passes. tools/check_user_text.py and its self-test pass.
CARGO_BUILD_JOBS=2 nice -n 10 cargo test --offline --locked -j 2 -p ricemath-cheb-capi --test pages: 2 passed, 0 failed.
Direct execution of python/tests/test_readme.py functions: 6 passed; test_readme_has_a_section_for_each_public_function fails on both this head and the exact base. Nine fast-transform and uncertainty sections are missing in the base.
ruff check --config tools/lint/ruff.toml python/tests/test_readme.py passes. git diff --check against the base passes.
All requested text edits are complete. The full tools/gate.sh run remains for the factory, as this session forbids that long run. No code, command, example output, or fixture changed.
