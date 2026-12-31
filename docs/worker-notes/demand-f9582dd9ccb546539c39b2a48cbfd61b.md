I read PLAN.md and the named regression tests.
The sdist test already has Unix guards around shell and mode operations.
I am locating the workflow template assertion that rejected the merged CI change, then I will update the workflow and its expected copy together.
The template failure was caused by the Alpine job running C workspace tests before building capi; I moved the build earlier in the template and updated the adaptation test.
Node platform-template tests passed (4/4); plain_api and sdist_licence_script passed (3/3 each); capi soname passed (2/2).
The sdist Unix guards, libm calls and refreshed pins, and SONAME search/skip logic were already correct in the merged base; no src/ files changed.
I ran git diff --check successfully. The full gate is prohibited by the run instructions; the factory will run it.
Final: focused evidence is complete; no whole-gate run was made.
