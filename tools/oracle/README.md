# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and sympy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `funcs.py` | The only Python text of the test functions (const3, line, poly5, exp, runge, nearpole, abs, osc), their derivatives and their intervals. One text for every number type (mpmath for route O, numpy float64 and float32 for the tolerance measure). `tests/common/mod.rs` (`func`) holds the same formulas in Rust. |
| `gen_fixtures.py` | Writes `points`, `coeffs`, `eval`, `interp`, `adaptive`, `calculus`, `algebra`, `roots` and `eigen` (each `.tsv` and `_f32.tsv`) and `MANIFEST`. Route O at 60 digits, cross-checked by route S (sympy, closed forms, trace and determinant); route X from numpy in float64; the tolerance factors by the rules in each file header. |

Run from the repository root (about 1 minute):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `funcs.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default 1) to refine the sample grids while keeping their original points and oracle checks; integer grids stop when all available lengths are present.
For K greater than 1, supply `--out DIR` (for example, `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out target/dense-fixtures`); this directory must be outside `tests/fixtures/`, and each dense header states the density.
