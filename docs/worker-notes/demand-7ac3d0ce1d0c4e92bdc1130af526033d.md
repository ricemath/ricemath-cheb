# Worker notes: CHEB-PYPI-WINDOWS-WHEEL-REPLAY

Plan: read wheels.yml step "Replay the fixtures through the installed wheel (pyo3 module)" and the
replay script it runs; find the program/file opened for from_fn lines (WinError 2); make it
Windows-safe (sys.executable, pathlib, .exe, shell=False list); check with actionlint and gate.sh.

- start: reading wheels.yml and the replay script.
