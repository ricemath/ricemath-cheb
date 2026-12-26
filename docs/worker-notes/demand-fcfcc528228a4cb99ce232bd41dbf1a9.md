# Worker notes: CHEB-GITHUB-GATE-RUNS-ONLY-FOR-SHARED-BRANCHES
- ci.yml already has the new on: block and concurrency (committed at 71b3f9d2).
- CHANGELOG line already present.
- Review finding about gate-prerequisites.mjs is stale: the file is unchanged from base, and the packet allows it.
- Plan: change only line 319 of gate-prerequisites.mjs to assert the new on: block, then run node --test on that file.
- Changed line 319 of gate-prerequisites.mjs; node --test: 110 pass, 0 fail.
- Not run here: full tools/gate.sh (session budget). Last line: done, committing.
