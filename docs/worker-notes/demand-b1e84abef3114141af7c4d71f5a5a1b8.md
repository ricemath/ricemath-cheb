I will add the optional cgo package over the existing C API.
I will first add fixture agreement tests and check that they fail.
I will map C error details to the pure Go error types and test callbacks and concurrent calls.
I will run the project gate and record one benchmark run in docs/go.md.
Read the header and Go replay helpers. The header has 21 numeric routines per precision. Added the first agreement and thread tests before the wrappers; the package must fail to compile now.
The initial tests failed with undefined wrapper names as expected. Added all 42 direct C wrappers and per-call callback handles. Building the release C library before the focused test.
