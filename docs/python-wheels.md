# pyrmathcheb wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action` with `manylinux: "2_28"`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_2_28_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_2_28_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | AMD64 | `windows-2022` | `win_amd64` |

The workflow builds no musllinux wheel.
The Linux wheels need glibc 2.28 or later.
The workflow sets no minimum macOS version.
No wheel has the tag `py3-none`.

## What is inside a wheel

- The compiled pyo3 module `pyrmathcheb/_native_pyo3` (the file name has `abi3` on Linux).
- The `ctypes` layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The C library in the folder `pyrmathcheb/_lib/`.
  The file is `libricemath_cheb_capi.so` on Linux and `libricemath_cheb_capi.dylib` on macOS.
  It is `ricemath_cheb_capi.dll` on Windows.
- The two licence files and a software bill of materials of the compiled module.

`import pyrmathcheb` loads the C library in all cases.
It uses the compiled module for the functions and the error classes.
It uses the `ctypes` layer when the compiled module cannot be imported.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.7 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the C library and then the wheel with maturin.
Each job installs the wheel in a new virtual environment.
It runs `python/tests/test_replay.py` against the installed wheel.
That test must use the compiled module.
The workflow keeps the wheels as workflow artifacts.
It has no upload step to a package index and uses no secret.
