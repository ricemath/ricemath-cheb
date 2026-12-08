# Install pyrmathcheb

## Install from PyPI

Run this command:

```sh
pip install pyrmathcheb
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathcheb
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathcheb
```

## Check the install

Run this code.
It is the example of the package README.

```python
import pyrmathcheb as rc

interval = (0.0, 2.0)
coeffs = [0.0] * 33
work = [0.0] * 33
length = rc.from_fn_adaptive(lambda t: t * t, interval, 1e-12, coeffs, work)
series = coeffs[:length]
print(f"value at 1.5: {rc.eval_series_on(interval, series, 1.5):.6f}")
print(f"integral: {rc.definite_integral(interval, series):.6f}")
```

It prints these lines:

```text
value at 1.5: 2.250000
integral: 2.666667
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.
Run them in the root folder of the repository.

1. Install Rust.
   The file `rust-toolchain.toml` names the version `1.100.1`.
2. Install Python 3.11 or later.
3. Install `maturin` 1.7 or later and before 2.
4. Build the C library.
   Copy it to the folder `python/pyrmathcheb/_lib/`:

   ```sh
   cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
   mkdir -p python/pyrmathcheb/_lib
   cp target/release/libricemath_cheb_capi.so python/pyrmathcheb/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   CARGO_TARGET_DIR=../target/pyo3 maturin build --release --offline --locked -j 2 --out ../target/wheels
   cd ..
   ```

6. Install the wheel:

   ```sh
   pip install target/wheels/pyrmathcheb-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the commands.
On macOS, copy `libricemath_cheb_capi.dylib`.
On Windows, copy `ricemath_cheb_capi.dll`.
The wheel has the compiled module `pyrmathcheb._native_pyo3` and the C library.

## Use your own C library

A source checkout has no compiled module.
It uses the `ctypes` layer with a C library that you build.
Build the C library in the root folder of the repository:

```sh
cargo build --release --locked -p ricemath-cheb-capi
```

The package looks for the C library in this order:

1. The file that the environment variable `RICEMATH_CHEB_LIB` names.
2. The folder `_lib/` next to `_native.py`.
3. The folder `target/release/` of the repository.

When `RICEMATH_CHEB_LIB` is set, the package tries only that file.
The file name is `libricemath_cheb_capi.so` on Linux.
It is `libricemath_cheb_capi.dylib` on macOS and `ricemath_cheb_capi.dll` on Windows.

```sh
PYTHONPATH=python RICEMATH_CHEB_LIB=target/release/libricemath_cheb_capi.so \
  python3 -c "import pyrmathcheb"
```

## Error when no library is found

When no library file exists, `import pyrmathcheb` raises `LibraryNotFoundError`.
The message names the value of `RICEMATH_CHEB_LIB` and the two other places.
It has this form:

```text
C library not found: tried RICEMATH_CHEB_LIB=None, <path to _lib/> and <path to target/release/>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathcheb
```
