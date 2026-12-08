# Worker notes: CHEB-PYPI-WINDOWS-WHEEL-REPLAY

Plan: read wheels.yml step "Replay the fixtures through the installed wheel (pyo3 module)" and the
replay script it runs; find the program/file opened for from_fn lines (WinError 2); make it
Windows-safe (sys.executable, pathlib, .exe, shell=False list); check with actionlint and gate.sh.

- start: reading wheels.yml and the replay script.
- 2026-12-08T23:14:03Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-7ac3d0ce1d0c4e92bdc1130af526033d.md, python/tests/test_replay.py.
- cause: reference_callback (only from_fn rows) builds ricemath_cheb_wasm.dll when absent, via
  subprocess ["/usr/bin/nice", ...]; that path does not exist on Windows -> WinError 2 per row.
- fix: cargo_build_command() starts plain "cargo" on win32 (shell=False list), nice via shutil.which
  elsewhere; new test_cargo_build_command_runs_on_windows; wheels.yml builds ricemath-cheb-wasm
  before the replay so the DLL exists. Runner/artifact names and publish job unchanged.
- tried a `noqa: S603`: the lint standard forbids noqa, so I removed it.
- actionlint call needed a permission prompt, so I skipped it per owner rule. Not run.
- tools/gate.sh: GATE GREEN (exit 0). Done.
