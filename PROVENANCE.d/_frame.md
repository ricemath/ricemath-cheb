# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| The definitions of the Chebyshev polynomials (`T_k(cos s) = cos(k s)`, the three-term recurrence) | textbook mathematics | not code | - | every formula of the seed, derived in the specs |
| The discrete Fourier sum and the identity 2jk = j^2 + k^2 - (j-k)^2 | textbook mathematics | not code | - | FFT cosine transforms and Bluestein convolution, derived here; no external source read |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (route O), imported by `tools/oracle/gen_fixtures.py` |
| sympy | 1.14.0 | BSD-3-Clause | documentation | exact rational coefficients (route S) in the generator |
| numpy (`numpy.polynomial.chebyshev`, `numpy.linalg.eigvals`) | 2.3.5 | BSD-3-Clause | documentation | route X values (float64, coarse) and the straight float implementations that set the tolerance factors; source not read |
| chebfun (MATLAB), chebpy (Python) | not installed | BSD-3-Clause | text and code allowed by licence | behaviour references named in the plan; not read for the seed (`read: none`) |
| Trefethen, Approximation Theory and Approximation Practice; Mason and Handscomb, Chebyshev Polynomials; Clenshaw 1955; Berrut and Trefethen 2004; Higham 2004; Good 1961; Francis 1961-62; Golub and Van Loan; Aurentz and Trefethen 2017 | as published | not code | text | the methods of the rows; none of them was read for the seed (`read: none`) |
<!-- parts -->

The Rust code is written new from the mathematical definitions. No upstream code is ported. Code that
was not read and not copied: chebfun, chebpy, numpy (its Chebyshev module and its LAPACK bindings),
LAPACK and EISPACK.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any
other GPL or LGPL code, ACM TOMS code, EISPACK and LAPACK source. Their existence may be named; their text
and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of chebfun or chebpy, or of LAPACK while writing this repository.

## Citations of the specs

The specs in `spec/` cite these sources. The "Read" column is the read state as the specs record it. `none` means that the authors did not read the source text.

| Source | Used for | Read |
|---|---|---|
| Clenshaw 1955, A note on the summation of Chebyshev series | series evaluation (`eval_series`) | none |
| Good 1961, The colleague matrix | real roots (`roots`) | none |
| Francis 1961, 1962, The QR transformation | eigenvalues (`hessenberg_eigenvalues`) | none |
| Berrut and Trefethen 2004, Barycentric Lagrange interpolation, SIAM Review | barycentric interpolation | none |
| Higham 2004, The numerical stability of barycentric Lagrange interpolation | barycentric interpolation | none |
| Aurentz and Trefethen 2017, Chopping a Chebyshev series | adaptive approximation (`from_fn_adaptive`) | none |
| Trefethen, Approximation Theory and Approximation Practice | Chebyshev theory | none |
| Mason and Handscomb 2003, Chebyshev Polynomials | Chebyshev theory | none |
| Golub and Van Loan, Matrix Computations, 4th ed. | eigenvalue methods | none |
| Wikipedia, article "Remez algorithm" (read on 2026-12-24) | minimax approximation (`minimax`) | via (task CHEB-REMEZ-MINIMAX-RS) |
| numpy 2.3.5 `numpy.polynomial.chebyshev` and `numpy.linalg.eigvals`, chebfun and chebpy | reference values or behaviour only | none (source not read) |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
