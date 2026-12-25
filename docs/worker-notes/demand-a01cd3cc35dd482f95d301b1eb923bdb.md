Plan: read AGENTS.md, check r/ perl/ java/ excel-xll/ for missing fns, add in order, commit per language.
R: added ops 80-84 in cheb.c, R wrappers, NAMESPACE, tests in test-replay.R; building capi to test
R passes tests (fast + amplitude_phase). next: R docs/user page, then Perl, Java, XLL
R done+committed (page too). next Perl
Perl done+committed, untested (no FFI::Platypus on box). next Java
Java code + FastTest written; next java README, coverage list, docs
Java done+committed. next Excel XLL
XLL: added 2 UDFs, ref test in harness.c, docs; building+wine
