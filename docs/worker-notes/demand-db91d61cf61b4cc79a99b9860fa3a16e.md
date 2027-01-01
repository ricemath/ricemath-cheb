I will check the eight named gaps against the Ada, Excel, and Perl APIs.
I will add missing functions or record technical coverage reasons, with language tests.
I will regenerate the gap lists and run the relevant focused gate checks.
The full gate is reserved for the factory under the session rules.

Checked the language coverage tests. Excel has callback exclusions; Ada has Work_Length. Perl fast transforms exist, so its old exclusion is stale.
Added Ada From_Fn and Perl fast_work_len after the new replay tests. Added Excel reasons and regenerated the lists: exactly eight task entries removed. Added edge tests; next compile and check the pages.
The language check passes with all eight gaps removed. The page check found the new Ada section needed the shared plain paragraph; fixed it. Ada edge tests needed vector equality visibility; fixed it.
Page checks now pass. Ada compilation found a long module comment; split it. mw-test collected zero tests with its default project setting; next use the explicit Cargo targets.
