# Milestone CHEB-MS-RELEASE-7b7a612a: Release: the next version

- CHEB-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/cheb: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 59dcff7f0dfff6a33c64b2500a6d11e8527c8083
- CHEB-PYTHON-PYO3-PYRMATHCHEB | Python pyrmathcheb by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - CHEB-PYTHON-PYO3-PYRMATHCHEB-1 | pyo3 package python/pyo3 with module pyrmathcheb._native_pyo3 and the exception classes of _errors.py | ccb054e9d30d7cf5bf4d2ab1f8489a9d36d322ff
    - CHEB-PYTHON-WHEEL-PYRMATHCHEB | Python wheel pyrmathcheb: the Rust C library inside a platform wheel, import package pyrmathcheb, gate step, wheel workflow | bd382e3bde89fc9daf28a32a852b40267055586e
  - CHEB-PYTHON-PYO3-PYRMATHCHEB-2 | pyo3 functions of pyrmathcheb by source module with equal names, signatures, defaults and error classes | d916db75122cb31bcd9c31c73262728bce428b0e
  - CHEB-PYTHON-PYO3-PYRMATHCHEB-3 | pyo3 replay with equal bits, maturin wheel switch in pyrmathcheb, wheels workflow, gate wheel step and docs | f7dd0087b090a82e6c56b7fcbd2ef4d0f696993a
