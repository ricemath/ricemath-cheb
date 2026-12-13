Plan: rewrite docs/matlab.md as a user page, create docs/excel.md (main, all 32 functions), keep docs/excel-xll.md with install text and links.
Method: a one-off generator builds per-function sections from docs/pages/functions.md; example outputs come from running Octave on the real MEX.
Tests: test_docs.m runs every example block; an Excel node test replays the formulas through the add-in code.
