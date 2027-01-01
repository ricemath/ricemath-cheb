# C library

## Number types

The plain functions take `double`. The `_f32` forms take and return `float`.
For example, `rm_cheb_eval_series_f32` with coefficients `{1, 2, 3}` and
`x = 0.5f` returns `0.5f` through its output pointer, with status 0.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each
real input. Arrays use `rm_cheb_slice_ratio`; intervals use
`rm_cheb_interval_ratio`. A zero denominator gives an input error.
All ratio forms in the current register have rounded results. They return
`double`, with the same bits as the plain function after input conversion.
For example, coefficients `{{1,1}, {2,1}, {3,1}}` and `x = {1,2}` passed
to `rm_cheb_eval_series_ratio` return `0.5`, with status 0.

The `_i64` forms take `int64_t` for real inputs. Arrays use
`rm_cheb_slice_i64`; intervals use `rm_cheb_interval_i64`. Results have the
same type as the ratio form. For example, coefficients `{1,2,3}` and `x = 0`
passed to `rm_cheb_eval_series_i64` return `-2.0`, with status 0.
An `int32_t` enters this form without loss. C can silently convert an `int64_t`
to `double`, including above 2^53. These forms instead reject an integer
that `double` cannot hold exactly, including 2^53 + 1. This rule also applies
to a ratio that reduces to such an integer. Other ratios round once to double.

A form with an input array takes an extra `rm_cheb_slice_mut work`, just
before `detail`. The caller supplies at least one double per input element.
The library allocates no storage. Work must be disjoint from input, output
and detail storage. On error, work contents are unspecified. Scalar outputs
change only on success. Error details use the same rules as the plain call.

`rm_cheb_from_fn_adaptive_ratio`: the existing callback returns double and
the output arrays hold double; it cannot carry exact callback values.
`rm_cheb_from_fn_adaptive_i64`: the existing callback returns double and
cannot carry integer callback values. Use its plain or f32 form.

The other functions with no ratio or integer form are exactly those marked
`-` in `docs/number-forms.tsv`. This includes the array output operations,
point and weight construction, eigenvalues, roots, Remez routines, fixed
callback construction and work-length helpers. Their existing bindings use
float or double arrays, callbacks or result structures. This task keeps those
bindings. The register gives the reason for each absent form.

Missing ratio and integer forms, by module:

| Module | Functions | Reason |
| --- | --- | --- |
| algebra | `series_add`, `series_multiply`, `series_multiply_x`, `series_from_monomial`, `series_to_monomial` | Output arrays use floating values. |
| barycentric | `barycentric_weights_second`, `barycentric_weights_first` | Output weights use floating values. |
| calculus | `derivative`, `integral`, `derivative_n`, `clenshaw_curtis_weights`, `fejer_weights` | Output arrays use floating values. |
| construct | `from_fn`, `series_quotient`, `series_compose` | The callback or output arrays use floating values. |
| eigen | `hessenberg_eigenvalues` | The input and output arrays use floating values. |
| points | `chebyshev_points_first`, `chebyshev_points_second` | Output points use floating values. |
| remez | `minimax_work_len`, `minimax`, `minimax_weighted` | Callbacks and result structures use floating values; the work-length helper has no real input. |
| roots | `roots`, `series_extrema` | Output arrays use floating values. |
| transform | `values_to_coeffs`, `coeffs_to_values`, `values_first_to_coeffs`, `coeffs_to_values_first`, `fast_work_len`, `values_to_coeffs_fast`, `values_first_to_coeffs_fast`, `coeffs_to_values_fast`, `coeffs_to_values_first_fast` | Output arrays use floating values; the work-length helper has no real input. |

`minimax_work_len` has no f32 form: it takes and returns only an array size.
