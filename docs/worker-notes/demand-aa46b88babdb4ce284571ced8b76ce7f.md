I will check the five language pages and their wording tests.
I will move build details into Technical notes and keep examples unchanged.
I will run the page checks and focused documentation tests.
I found no fixed wording in the tests or generators. I moved the page text and kept code blocks unchanged.
The page check and its self-test pass. The Python readme test fixes the section list, so I updated that list and its public-text scope.
The C page tests pass (2 tests). Python examples and section-order checks pass; the pre-existing API section test lacks nine fast and uncertainty sections.
The criteria 1 to 4 check passes for all five pages against the exact base. It checks prose, headings, footers, code blocks, table rows, and inline names.
The shell git shim shortens output, so the preservation check uses /usr/bin/git show for exact base bytes.
The existing Python API-section test fails on the base too. This row does not add the nine missing function sections.
