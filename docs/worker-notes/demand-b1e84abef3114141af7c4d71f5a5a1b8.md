I will add the optional cgo package over the existing C API.
I will first add fixture agreement tests and check that they fail.
I will map C error details to the pure Go error types and test callbacks and concurrent calls.
I will run the project gate and record one benchmark run in docs/go.md.
Read the header and Go replay helpers. The header has 21 numeric routines per precision. Added the first agreement and thread tests before the wrappers; the package must fail to compile now.
The initial tests failed with undefined wrapper names as expected. Added all 42 direct C wrappers and per-call callback handles. Building the release C library before the focused test.
- 2026-12-02T22:51:18Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-b1e84abef3114141af7c4d71f5a5a1b8.md, go/cgo/callbacks.go, go/cgo/chebcgo.go, go/cgo/chebcgo_test.go, go/cgo/doc.go.
Focused tests pass: interpolation has 167/200 equal-bit f64 rows and 200/200 f32 rows. Next I will extend replay to every C routine, check typed errors and callback panic recovery, then run the gate.
The extended replay found a test setup error: evaluation fixtures use csum and dterm, not the calculus unit column. Corrected the replay setup. Lint also found a cgo-generated callback expression issue; I will use local callback variables to avoid it.
All routine groups except the definite-integral test setup pass their fixture checks. Added common result helpers. I am reducing repeated wrapper code to keep the row within its line limit, without dropping fixture coverage.
- 2026-12-02T22:54:53Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: docs/worker-notes/demand-b1e84abef3114141af7c4d71f5a5a1b8.md, go/cgo/callbacks.go, go/cgo/chebcgo.go, go/cgo/chebcgo_test.go, go/cgo/doc.go.
Replaced repeated C calls with one dispatch layer for each precision and generic Go helpers for output, scalar, and count results. This keeps the C boundary in one place. Continuing the typed-error and callback tests.
- 2026-12-02T22:57:54Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: docs/worker-notes/demand-b1e84abef3114141af7c4d71f5a5a1b8.md, go/cgo/callbacks.go, go/cgo/chebcgo.go, go/cgo/chebcgo_test.go, go/cgo/doc.go.
The full optional fixture replays passed, but exceeded the line cap. Kept the required interp.tsv replay in both precisions and table-driven agreement checks for all 42 wrappers. Added typed-error, callback panic, nested-call, and benchmark tests. No Rust property-test ports were added.
The focused race test is now fast after removing optional replays. Required interpolation replay gives 167/200 and 200/200 equal-bit rows. The zero interval has a C-only constructor check, so its test now checks the C error field directly. Added the Go guide section and measured benchmark table.
The package now has exactly 800 lines in its four Go files. All six mapped error kinds have tests. The gate has passed fixture checks, Rust lint, C checks, and has reached Rust tests. No protected source, gate, module, or fixture file changed.
Latest focused validation passes: golangci-lint has zero issues and go test -race passes in 1.103 seconds including race-detector shutdown. The gate has passed all workspace Rust tests and documentation tests; it is checking the validation report next.
