Plan: rewrite docs/matlab.md as a user page, create docs/excel.md (main, all 32 functions), keep docs/excel-xll.md with install text and links.
Method: a one-off generator builds per-function sections from docs/pages/functions.md; example outputs come from running Octave on the real MEX.
Tests: test_docs.m runs every example block; an Excel node test replays the formulas through the add-in code.
- 2026-12-13T23:43:18Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-2bb564a74f5e47c9b2a7dbaf64a4d04b.md.
- 2026-12-13T23:44:19Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-2bb564a74f5e47c9b2a7dbaf64a4d04b.md.
Wrote docs/excel.md, rewrote docs/matlab.md, linked excel-xll.md; test_docs.m and excel/tests/docs.test.ts run every example. Next: tsc check, commit.
