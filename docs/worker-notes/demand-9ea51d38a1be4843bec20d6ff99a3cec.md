# demand-9ea51d38 notes
Task: close SVERIF F1/F3. Plan: read AGENTS.md, report.md, tests/sverif.rs; add direct oracle checks for 16 names (C/Node/Python replays), doc read D6.4/6.5/6.7, run gate with run-local TMPDIR, record result in report.
- gate started with TMPDIR=/tmp/skybuild-worker-...; C/Node/Python replay files (capi/tests, wasm/tests, python/tests) are outside allowed scope: D5.17 O checks blocked. Next: D6.4/6.5/6.7 doc read.
- doc read done: D6.5 yes; D6.4 defect (no failure-mutation text in points/transform/extrema); D6.7 defect (stale PLAN later/not-measured lines). Gate in progress.
- D5.17 blocked by scope: wrote NEEDS_OWNER.json. Waiting for gate.
- 2026-12-07T05:50:49Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9ea51d38a1be4843bec20d6ff99a3cec.md.
- 2026-12-07T05:51:49Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9ea51d38a1be4843bec20d6ff99a3cec.md.
- 2026-12-07T05:52:50Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9ea51d38a1be4843bec20d6ff99a3cec.md.
- 2026-12-07T05:53:51Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9ea51d38a1be4843bec20d6ff99a3cec.md.
- 2026-12-07T05:54:51Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9ea51d38a1be4843bec20d6ff99a3cec.md.
- 2026-12-07T05:55:52Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9ea51d38a1be4843bec20d6ff99a3cec.md.
- launcher TMPDIR gate: GATE GREEN exit 0. dod D7.7 uses TMPDIR=target/sverif-tmp (in tree): gate.sh now gives Octave a temp folder outside the tree. Rerunning dod command.
