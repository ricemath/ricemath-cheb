# demand-f1db6312 notes
Task: fix gate failure (exit 1, a node test fails: "# fail 1") on pyrmcheb wheel branch.
Plan: run tools/gate.sh, find failing step, fix within file set, rerun gate, commit.
- gate test 40 fails: wheel step SKIPPED line; changed to fail on missing setuptools/wheel; rerunning gate
- 2026-12-07T19:09:30Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:10:31Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:11:31Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:12:33Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:13:34Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:14:34Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:15:37Z launcher: no commit for 60 s; 457 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:16:38Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:17:39Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- gate rerun in progress (long build)
- 2026-12-07T19:19:48Z launcher: no commit for 61 s; 707 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:20:50Z launcher: no commit for 60 s; 769 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:21:53Z launcher: no commit for 61 s; 832 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:22:53Z launcher: no commit for 60 s; 892 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:23:54Z launcher: no commit for 60 s; 953 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:24:57Z launcher: no commit for 61 s; 1016 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:25:58Z launcher: no commit for 60 s; 1077 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:26:58Z launcher: no commit for 60 s; 1138 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:27:59Z launcher: no commit for 60 s; 1198 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:29:02Z launcher: no commit for 61 s; 1262 s elapsed. Files changed so far: docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- added wheels.yml, docs/python.md Install section, README line; running gate again
- gate rerun 2 started in background; waiting
- 2026-12-07T19:30:36Z launcher: no commit for 60 s; 1355 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:31:37Z launcher: no commit for 61 s; 1417 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:32:39Z launcher: no commit for 60 s; 1478 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
- 2026-12-07T19:33:43Z launcher: no commit for 61 s; 1542 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-f1db6312c3b1490aa35e7d95ae13cad6.md, tools/gate.sh.
