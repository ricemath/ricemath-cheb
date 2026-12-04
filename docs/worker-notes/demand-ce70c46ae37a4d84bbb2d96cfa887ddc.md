Read PLAN.md, AGENTS.md and PROVENANCE.md for the repair scope.
The prior change exceeds the 400-line C budget. Reduce repeated harness code.
Keep the document checks and example output intact. Run the XLL checks and project gate.
Reused invoke() for all four document examples; reflowed guide prose to reduce the added-line count.
The repair is below 400 added lines. The full gate is running; next check the Wine example mismatch failure.
The first gate stopped at a read-only staticcheck cache. Restarted with XDG_CACHE_HOME under target/.
- 2026-12-04T14:51:01Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-ce70c46ae37a4d84bbb2d96cfa887ddc.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Windows cross build, clang-tidy and cppcheck pass. Wine cannot start: /run/user/1000/wine is read-only, even with a local runtime path.
Finished the budget repair. The gate reaches Wine; the harness success and negative checks need a host where Wine can start.
