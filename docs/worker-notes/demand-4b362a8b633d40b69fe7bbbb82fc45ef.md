Plan: read AGENTS.md, inspect fortran/ and cobol/ for 5/6 missing fns, add them with tests+docs.
- t5: fortran module generated from gen_module.py ROUTINES; adding 5 rows + replay cases. Next: look at replay/fixture_results ids 34-42.
- t12: generator, calls.inc, replay 2nd pass, check.sh done; running fortran check next, then errors.f90 tests, README, then COBOL
- t25: fortran done+tested (replay 5711 ok). README fortran section added. Next COBOL.
- t38: cobol replay cases + check.sh pass. Next: cobol errors.cob, README cobol, docs/pages/functions.md, CHANGELOG, gate
- t48: cobol/docs/changelog done; running gate
