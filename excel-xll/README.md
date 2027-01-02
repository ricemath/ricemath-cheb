# Excel XLL add-in

The add-in exports worksheet functions with the `CHEB` prefix.
See [the XLL guide](../docs/excel-xll.md) for the function table and build steps.

`CHEB.MINIMAX_WORK_LEN(degree)` gives the C scratch length in elements.
The degree must be an integer from 0 to 50. Invalid degrees give `#NUM!`.
`CHEB.VERSION()` gives the C library version as text.

The worksheet interface cannot supply a C function callback.
Thus `from_fn`, `from_fn_adaptive`, `minimax` and `minimax_weighted`
have technical exceptions in [the coverage table](../docs/language-coverage.md).
Use sampled values with the transform functions to build coefficients.

The C harness checks registration, result bits, error cases and the guide.
Its gap tests replay `tests/data/plain_api.tsv` for the minimax scratch length,
check boundary degrees, and compare version text with the C library.

The `_ratio` and `_i64` C forms are not worksheet functions.
The forms of this language come with its own task. See the
[coverage table](../docs/language-coverage.md) for this reason.
Coverage defers these endings only when the plain UDF name is present.
The native test `tests/number_forms.c` checks both endings and unknown names.

- `rm_cheb_eval_series_batch`: the other languages get the batch calls with a later task.

- `rm_cheb_eval_series_on_batch`: the other languages get the batch calls with a later task.
