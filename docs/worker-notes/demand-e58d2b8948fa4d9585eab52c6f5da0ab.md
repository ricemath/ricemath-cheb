# Worker notes: CHEB-USER-PAGES-HAVE-NO-INTERNAL-TEXT (fix attempt)

- Goal of this attempt: clear the ruff finding EXE001 (shebang present, file not executable) on tools/check_user_text.py.
- chmod +x was denied by the permission prompt; I removed the shebang line instead. gate.sh runs the file as `python3 -I`, so nothing else changes.
- Ran `python3 -I tools/check_user_text.py --self-test` (ok, 7 cases) and the checker on the repo (ok).
- Not run: the whole gate (too slow for this session), and no other gate step.
- Remaining from the original task text (text edits in spec/, docs, citations) were not re-checked in this attempt.
