Plan: add capi/build.rs (SONAME / install_name link args), a capi/tests SONAME test (readelf), workflow checks in c-release.yml, CHANGELOG.d line. Gate red on head: a failing TAP subtest (fail 1) must be fixed in code/tests, not weakened.
Scope: size s. Run only focused tests, not full gate (22-29 min).
Ran node --test gate-prerequisites: find the one failing subtest.
Pinned copy is docs/sources/ci-template/c-release.yml; apply the workflow diff to it, then run the node test.
Node tests 115/0 pass; soname tests 2/2 pass. Committing.
