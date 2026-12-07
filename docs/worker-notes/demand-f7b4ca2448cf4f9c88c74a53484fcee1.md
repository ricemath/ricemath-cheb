# demand-f7b4ca2448cf4f9c88c74a53484fcee1
Plan: fix clippy errors in capi/tests/replay.rs (too_many_lines, unwrap, neg cmp, indexing) so tools/gate.sh is GREEN.
Why: review found gate exits 101 on capi replay test compile under clippy -D.
No library code change; keep O assertions of the 16 names.
- spliced RouteO rewrite into capi/tests/replay.rs; running clippy
- clippy clean, replay test passes (11 ok); committing, then full gate with run-local TMPDIR
- 2026-12-07T06:20:27Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-f7b4ca2448cf4f9c88c74a53484fcee1.md.
- 2026-12-07T06:21:28Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-f7b4ca2448cf4f9c88c74a53484fcee1.md.
- 2026-12-07T06:22:29Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-f7b4ca2448cf4f9c88c74a53484fcee1.md.
- 2026-12-07T06:23:29Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-f7b4ca2448cf4f9c88c74a53484fcee1.md.
- 2026-12-07T06:24:30Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-f7b4ca2448cf4f9c88c74a53484fcee1.md.
- 2026-12-07T06:25:30Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-f7b4ca2448cf4f9c88c74a53484fcee1.md.
- 2026-12-07T06:26:31Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-f7b4ca2448cf4f9c88c74a53484fcee1.md.
- tools/gate.sh exit 0, last line GATE GREEN (session TMPDIR; explicit run-local TMPDIR override needed approval, not run). Done.
