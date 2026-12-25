start: read AGENTS.md, survey java/fortran/excel-xll/cobol for the 12 missing functions
java: added U methods + tests + README; building capi to test
- 2026-12-25T19:56:17Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-81e1f2ec34764b94acbaf38b6add051a.md, java/README.md, java/src/main/java/com/ricemath/cheb/Cheb.java, java/src/main/java/com/ricemath/cheb/UncertainValue.java, java/src/main/java/com/ricemath/cheb/UncertainValueF32.java, java/src/test/java/com/ricemath/cheb/ErrorTest.java, java/src/test/java/com/ricemath/cheb/ReplayTest.java.
java done+committed; next fortran
fortran done (U routines, replay, errors, coverage script); next excel-xll
- 2026-12-25T19:59:28Z launcher: no commit for 62 s; 342 s elapsed. Files changed so far: docs/worker-notes/demand-81e1f2ec34764b94acbaf38b6add051a.md, fortran/README.md, fortran/src/ricemath_cheb.f90, fortran/test/calls.inc, fortran/test/errors.f90, fortran/test/replay.f90, fortran/tools/check.sh, fortran/tools/check_coverage.py, fortran/tools/gen_module.py, java/README.md, java/src/main/java/com/ricemath/cheb/Cheb.java, java/src/main/java/com/ricemath/cheb/UncertainValue.java.
xll: designing shapes binwork+extrema in xll.c/udf_list.h/harness.c; reference check reads tests/data tsv
