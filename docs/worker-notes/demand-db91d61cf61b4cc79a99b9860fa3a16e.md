I will check the eight named gaps against the Ada, Excel, and Perl APIs.
I will add missing functions or record technical coverage reasons, with language tests.
I will regenerate the gap lists and run the relevant focused gate checks.
The full gate is reserved for the factory under the session rules.

Checked the language coverage tests. Excel has callback exclusions; Ada has Work_Length. Perl fast transforms exist, so its old exclusion is stale.
Added Ada From_Fn and Perl fast_work_len after the new replay tests. Added Excel reasons and regenerated the lists: exactly eight task entries removed. Added edge tests; next compile and check the pages.
The language check passes with all eight gaps removed. The page check found the new Ada section needed the shared plain paragraph; fixed it. Ada edge tests needed vector equality visibility; fixed it.
Page checks now pass. Ada compilation found a long module comment; split it. mw-test collected zero tests with its default project setting; next use the explicit Cargo targets.
- 2027-01-01T02:02:44Z launcher: no commit for 61 s; 316 s elapsed. Files changed so far: CHANGELOG.d/last-functions-1.md, ada/src/ricemath_cheb-construct.adb, ada/src/ricemath_cheb-construct.ads, ada/tests/test_construct.adb, docs/ada.md, docs/language-coverage.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-db91d61cf61b4cc79a99b9860fa3a16e.md, perl/README.md, perl/lib/Math/RiceMath/Cheb.pm, perl/lib/Math/RiceMath/Cheb/FFI.pm.
Ada numeric replay and edge tests pass for both precisions; its page test required Call, Units, Errors, Example and the bare routine name. Added these. Perl dependencies load with the gate PERL5LIB, and the C library build passes.
The focused Rust tests pass (11 tests). Perl replay passed but two assertions failed: a regex with ignored spaces and the coverage test asking for a separate f32 count. Fixed the regex and mapped that precision-independent count to the same API, keeping the out-of-scope f32 gap list unchanged.
The focused Perl run passes all 806 assertions and perlcritic passes. The page and language checks pass. The full Ada suite passes all 28 tests. Running final formatting, full Perl folder tests, and exact base-gap comparison.
All language tests pass: Ada 28, Perl 1120, Excel coverage 1, Rust coverage/parity 11. The base comparison confirms exactly 2 Ada, 5 Excel, and 1 Perl gaps removed, with no added line. The factory must run the full gate.
Finished the task code, replay tests, docs, coverage reasons, and generated gap lists. Focused checks pass; no full gate run under the session rule.
