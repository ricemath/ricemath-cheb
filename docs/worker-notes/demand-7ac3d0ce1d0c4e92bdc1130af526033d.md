# Worker notes: CHEB-PYPI-WINDOWS-WHEEL-REPLAY

Plan: read wheels.yml step "Replay the fixtures through the installed wheel (pyo3 module)" and the
replay script it runs; find the program/file opened for from_fn lines (WinError 2); make it
Windows-safe (sys.executable, pathlib, .exe, shell=False list); check with actionlint and gate.sh.

- start: reading wheels.yml and the replay script.
- 2026-12-08T23:14:03Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-7ac3d0ce1d0c4e92bdc1130af526033d.md, python/tests/test_replay.py.
