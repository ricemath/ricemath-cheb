I will inspect Python test and gate conventions, then add a worked examples page check.
I will run focused checks only, as this session forbids the whole gate.
I found the gate runs named tools/gate.d steps, not all Python tests. I added a dedicated gate step and page parser.
The focused gate step passed: release C library build, page test, and Ruff lint. Shell syntax and diff whitespace checks also passed.
Final check complete; the page parser covers missing Python blocks, missing page, empty page, and exact output text.
