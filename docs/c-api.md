# C library

The C library in `capi/` is a thin layer over the Rust crate. It has no formula
of its own. Each result has the bits of the Rust result for the same inputs
and callback values. The header is [`ricemath_cheb.h`](../capi/include/ricemath_cheb.h).
The library is not published.

## Build and link

Run from the repository root:

```sh
cargo build --release -p ricemath-cheb-capi
```

On Linux, compile and link a C program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cheb_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The C library uses `std`. A `no_std` build of the C library is not made yet.
The Rust core supports `no_std`.

## Names and types

The name is `rm_cheb_<routine>` for f64 (`double`). Add `_f32` for f32 (`float`).
The arguments of the Rust routine stay in the same order. The C callback is
followed by its `ctx`. A scalar result uses an output pointer; roots use
`size_t *count`, and adaptive construction uses `size_t *len`.
Each numeric function has a final `rm_cheb_error_detail *detail` argument.
Each numeric function returns an `int32_t` error code.

The header defines these structs, passed by value:

```c
typedef struct rm_cheb_slice { const double *ptr; size_t len; } rm_cheb_slice;
typedef struct rm_cheb_slice_mut { double *ptr; size_t len; } rm_cheb_slice_mut;
typedef struct rm_cheb_interval { double a; double b; } rm_cheb_interval;
```

The `_f32` structs have the same fields, with `float` in place of `double`.
Slice lengths count elements, not bytes. An interval requires finite ends,
`a < b`, and a positive half-width `b/2 - a/2` in its type.

## Routines

The table lists all 34 routines by module. Each function name below has the
prefix `rm_cheb_`; each also has an `_f32` form. Arguments are in C order.
The table omits the final `detail` argument.
Here `S` means `rm_cheb_slice`, `M` means `rm_cheb_slice_mut`, and `I` means
`rm_cheb_interval`. For `_f32`, use their `_f32` forms, replace `double` with
`float`, and use `rm_cheb_fn_f32`. `N` is `coeffs.len`.
`MAX_LEN` is 4097 and `MAX_ORDER` is 256.

| Module | Routine | C arguments | Output length and size rules |
|---|---|---|---|
| points | `chebyshev_points_first` | `M out` | `out.len` points; 1 to MAX_LEN |
| points | `chebyshev_points_second` | `M out` | `out.len` points; 1 to MAX_LEN |
| clenshaw | `eval_series` | `S coeffs, double x, double *out` | One scalar; 1 <= N <= MAX_LEN |
| clenshaw | `eval_series_on` | `I interval, S coeffs, double t, double *out` | One scalar; 1 <= N <= MAX_LEN |
| transform | `values_to_coeffs` | `S values, M coeffs` | `coeffs.len = values.len`; 1 to MAX_LEN |
| transform | `coeffs_to_values` | `S coeffs, M values` | `values.len = N`; 1 <= N <= MAX_LEN |
| transform | `values_first_to_coeffs` | `S values, M coeffs` | `coeffs.len = values.len`; 1 to MAX_LEN |
| transform | `coeffs_to_values_first` | `S coeffs, M values` | `values.len = N`; 1 <= N <= MAX_LEN |
| barycentric | `barycentric_weights_first` | `M out` | `out.len` weights; 1 to MAX_LEN |
| barycentric | `barycentric_weights_second` | `M out` | `out.len` weights; 1 to MAX_LEN |
| barycentric | `barycentric_eval` | `S values, double x, double *out` | One scalar; 1 <= values.len <= MAX_LEN |
| barycentric | `barycentric_eval_first` | `S values, double x, double *out` | One scalar; 1 <= values.len <= MAX_LEN |
| barycentric | `barycentric_derivative` | `S values, double x, double *out` | One derivative value; 1 <= values.len <= MAX_LEN |
| barycentric | `barycentric_derivative_first` | `S values, double x, double *out` | One derivative value at first-kind points; 1 <= values.len <= MAX_LEN |
| construct | `from_fn` | `rm_cheb_fn f, void *ctx, I interval, M coeffs, M work` | N coefficients; 1 <= N <= MAX_LEN; work.len >= N |
| adaptive | `from_fn_adaptive` | `rm_cheb_fn f, void *ctx, I interval, double tol, M coeffs, M work, size_t *len` | First `*len` coefficients; capacity N >= 33; see below |
| calculus | `derivative` | `I interval, S coeffs, M out` | `out.len = N`; 1 <= N <= MAX_LEN |
| calculus | `integral` | `I interval, S coeffs, M out` | `out.len = N + 1`; 1 <= N <= MAX_LEN |
| calculus | `definite_integral` | `I interval, S coeffs, double *out` | One scalar; 1 <= N <= MAX_LEN |
| algebra | `series_add` | `S a, S b, M out` | `out.len = max(a.len, b.len)`; input lengths 1 to MAX_LEN |
| algebra | `series_multiply` | `S a, S b, M out` | `out.len` coefficients of the product, truncated; all lengths 1 to MAX_LEN |
| eigen | `hessenberg_eigenvalues` | `M h, size_t n, M re, M im` | `re.len = im.len = n`; h.len = n*n; 1 <= n <= MAX_ORDER; h changes |
| roots | `roots` | `I interval, S coeffs, M out, M work, size_t *count` | First `*count` roots; out.len >= d; work.len >= d*d + 2*d |
| roots | `series_extrema` | `I interval, S coeffs, M work, M out` | out.len = 4: min location, min value, max location, max value; work.len >= N + d*d + 2*d |
| construct | `series_quotient` | `S a, S b, M coeffs, M work` | N coefficients; 1 <= N <= MAX_LEN; work.len >= 2*N |
| construct | `series_compose` | `S f, S g, M coeffs, M work` | N coefficients; 1 <= N <= MAX_LEN; work.len >= 2*N |
| algebra | `series_multiply_x` | `S coeffs, M out` | `out.len = a.len + 1`; coeffs.len 1 to MAX_LEN |
| algebra | `series_from_monomial` | `S a, M out` | `out.len = a.len`; 1 to MAX_LEN; Chebyshev coefficients of the monomial series |
| algebra | `series_to_monomial` | `S coeffs, M out, M work` | `out.len = coeffs.len`; 1 to MAX_LEN; work.len >= 2 * coeffs.len |
| calculus | `derivative_at` | `I interval, S coeffs, double t, double *out` | One scalar; 1 <= N <= MAX_LEN |
| calculus | `derivative_n` | `I interval, S coeffs, size_t m, M out` | `out.len = N`; m-th derivative series; 1 <= N <= MAX_LEN |
| calculus | `integral_between` | `I interval, S coeffs, double u, double v, double *out` | One scalar; 1 <= N <= MAX_LEN |
| calculus | `clenshaw_curtis_weights` | `M out` | `out.len` weights; 1 to MAX_LEN |
| calculus | `fejer_weights` | `M out` | `out.len` weights; 1 to MAX_LEN |
| barycentric | `barycentric_derivative` | `S values, double x, double *out` | One derivative in unit coordinates; second-kind samples |
| barycentric | `barycentric_derivative_first` | `S values, double x, double *out` | One derivative in unit coordinates; first-kind samples |
| roots | `series_extrema` | `I interval, S coeffs, M out, M work` | out.len = 4: min location, min value, max location, max value; work.len >= N + d*d + 2*d |
| construct | `series_quotient` | `S a, S b, M coeffs, M work` | N coefficients; work.len >= 2*N; b is nonzero at samples |
| construct | `series_compose` | `S f, S g, M coeffs, M work` | N coefficients; work.len >= 2*N; g maps samples into [-1, 1] |

Adaptive construction needs finite `0 < tol < 1`. It tries sizes 17, 33, 65,
and so on, up to `min(N, MAX_LEN)`. `work.len` must hold the largest size
in that sequence. On success, `*len` is the chopped length.
For roots, `1 <= N <= MAX_LEN`, and the trimmed degree `d` must not exceed
MAX_ORDER. The zero series is invalid. See the Rust specs in [`spec/`](../spec/)
for the range and error rules of each routine.

## Callbacks

```c
typedef double (*rm_cheb_fn)(double t, void *ctx);
typedef float (*rm_cheb_fn_f32)(float t, void *ctx);
```

The construction routines call `f(t, ctx)` at points in the interval. They pass
`ctx` unchanged; it may be null. The caller must keep the callback and its
context valid for the call. A null callback gives code 263 (kind 7 at `f`).
The callback must not unwind across the C boundary. A value that is not finite
gives code 257 (kind 1 at `f`). A callback may call the library again, with
separate writable storage. Each call returns its own error code.

## Error kinds and outputs

| Kind | Name from `rm_cheb_status_name` | Meaning |
|---|---|---|
| 0 | `ok` | The call succeeded. |
| 1 | `invalid_input` | An input is invalid. |
| 2 | `too_large` | A size exceeds the limit. |
| 3 | `length_mismatch` | Slice lengths differ. |
| 4 | `slice_too_short` | A slice is too short. |
| 5 | `empty_slice` | A required slice is empty. |
| 6 | `no_convergence` | An iteration did not converge. |
| 7 | `null_pointer` | A required pointer is null. |
| 8 | `panic` | A Rust panic was caught at the boundary. |
| 9 | `unknown_error` | The core returned an unknown error. |

The header also gives these kinds as `RM_CHEB_*` constants.
`rm_cheb_status_name` returns `unknown` for a kind outside this table.
It and `rm_cheb_version()` return static, zero-terminated strings. Do not free
them.

A scalar `*out`, `*count`, or `*len` is written only on status 0.
Output arrays are not specified after an error, except that adaptive
construction keeps the coefficients of the largest size on kind 6.
On success, only the first `*count` roots or `*len` adaptive coefficients
are the result. Check the status before you use any result.

A Rust panic that unwinds is caught and gives status 8. No Rust unwind leaves
the boundary. An abort cannot be caught. This does not permit a callback to
unwind or make an invalid pointer safe.

## Slices and threads

A null `ptr` with `len = 0` is an empty slice. A routine that needs a nonempty
slice returns kind 5 for it. A null `ptr` with positive `len` gives kind 7.
Every nonempty array must be live and aligned for its element type, with
storage for `len` elements. Its byte length must fit in `isize`.
Scalar output pointers must be nonnull, aligned, and writable.
Arrays of one call must not overlap. Scalar output storage must also be
separate from the arrays. The caller keeps all storage valid until return.

The library allocates nothing. The caller gives all output arrays and `work`
arrays. Threads may call the library at the same time with separate writable
storage. The library has no state. The caller must synchronize any shared context.

## Error codes

Success returns 0. An error returns `kind + 256 * (position + 1)`.
The position is zero-based among all C arguments, including output pointers.
If no argument applies, the code is the kind alone. A panic returns 8.
An unknown core error returns 9. The f32 functions use the same positions.

Use `rm_cheb_error_kind(code)` (or `code & 255`) for the kind.
Use `rm_cheb_error_kind_name(code)` for its static name, or pass the decoded
kind to `rm_cheb_status_name`. Use `(code >> 8) - 1` for the position;
-1 means that no argument applies. For example, 775 means kind 7 at position 2.
A code can move to another thread. Decode it after any other call on any thread.
No stored error or second error query is needed.

The table lists the argument names in position order, starting at 0.
All function names have the prefix `rm_cheb_`; each also has an `_f32` form.

| Functions | Arguments in position order |
|---|---|
| `chebyshev_points_first`, `chebyshev_points_second`, `barycentric_weights_first`, `barycentric_weights_second` | `out` |
| `eval_series` | `coeffs`, `x`, `out` |
| `eval_series_on` | `interval`, `coeffs`, `t`, `out` |
| `values_to_coeffs`, `values_first_to_coeffs` | `values`, `coeffs` |
| `coeffs_to_values`, `coeffs_to_values_first` | `coeffs`, `values` |
| `barycentric_eval`, `barycentric_eval_first`, `barycentric_derivative`, `barycentric_derivative_first` | `values`, `x`, `out` |
| `derivative`, `integral`, `definite_integral` | `interval`, `coeffs`, `out` |
| `series_add`, `series_multiply` | `a`, `b`, `out` |
| `hessenberg_eigenvalues` | `h`, `n`, `re`, `im` |
| `roots` | `interval`, `coeffs`, `out`, `work`, `count` |
<<<<<<< HEAD
| `series_extrema` | `interval`, `coeffs`, `out`, `work` |
=======
| `series_extrema` | `interval`, `coeffs`, `work`, `out` |
>>>>>>> origin/dev-001
| `series_quotient` | `a`, `b`, `coeffs`, `work` |
| `series_compose` | `f`, `g`, `coeffs`, `work` |
| `series_multiply_x` | `coeffs`, `out` |
| `series_from_monomial` | `a`, `out` |
| `series_to_monomial` | `coeffs`, `out`, `work` |
| `derivative_at` | `interval`, `coeffs`, `t`, `out` |
| `derivative_n` | `interval`, `coeffs`, `m`, `out` |
| `integral_between` | `interval`, `coeffs`, `u`, `v`, `out` |
| `clenshaw_curtis_weights`, `fejer_weights` | `out` |
| `from_fn` | `f`, `ctx`, `interval`, `coeffs`, `work` |
| `from_fn_adaptive` | `f`, `ctx`, `interval`, `tol`, `coeffs`, `work`, `len` |

The core error name selects the argument. In a function with `interval`,
core names `a` and `b` both select `interval`. In `series_add` and
`series_multiply`, they select the actual `a` and `b` arguments.
In `series_compose`, core fields `a` and `b` select C arguments `f` and `g`.
Any unmatched name has no position. A null pointer selects its own argument.
The order of null checks stays the same.

The code does not carry which interval end is wrong. It does not carry
`expected` (limit or needed size), `found` (supplied size), or the reason text.

## Error details

The last argument of all 68 numeric functions is `rm_cheb_error_detail *detail`.
It may be null. A null detail does not change the returned code.
`rm_cheb_status_name`, `rm_cheb_error_kind`, `rm_cheb_error_kind_name`, and
`rm_cheb_version` have no detail argument.

The C layout is the same for f64 and f32. Its size is 208 bytes.

| Member | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned code. `set` marks valid number fields:

| Bit constant | Value | Member |
|---|---|---|
| `RM_CHEB_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_CHEB_DETAIL_FOUND` | 2 | `found` |
| `RM_CHEB_DETAIL_INDEX` | 4 | `index` |
| `RM_CHEB_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_CHEB_DETAIL_FOUND_VALUE` | 16 | `found_value` |

Only `expected` and `found` are used in this version. `TooLarge` gives
`found = value` and `expected = max`. `LengthMismatch` gives both sizes.
`SliceTooShort` gives `expected = needed` and `found` as the supplied size.
All unused number fields are zero.

The code selects the C argument. `field` keeps the core name. For example,
an invalid interval end can give code 257 for `interval` and field `b`.
`reason` keeps the core reason. Both text arrays contain zero-terminated
UTF-8, with at most 31 and 127 text bytes. Unused text bytes are zero.

The library writes the whole struct on every outcome, once at the end of
the call. It does not read the previous contents. Success makes every byte
zero. The detail write follows all result writes and the panic check.

Use one struct per call in progress. A nested call from a callback uses its
own struct. A nonnull detail pointer must be aligned, live, and writable.
It must not overlap any other argument storage. These conditions are not
checked. Keep the storage valid until return. The library stores no error
state. Each thread uses its own storage.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) constructs a series for
`exp(t)` on `[0, 1]`, evaluates and integrates it, finds the roots of
`T_2(x) - 0.5` on `[-1, 1]`, makes five f32 points, and decodes an error code.
Use this path in place of `prog.c` in the commands above. The gate builds it
with both libraries and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
adaptive: 0 11
value: 1.6487212707001275
integral: 1.7182818284590451
roots: 2 -0.86602540378443871 0.8660254037844386
points: -1 -0.707106769 0 0.707106769 1
error: 261 empty_slice 0 (kind 5)
field: coeffs
```

## Added interpolation and construction functions

Each function below also has an `_f32` form. Each takes `detail` last.

| Function | Arguments before detail | Result and length rules |
|---|---|---|
| `rm_cheb_barycentric_derivative`, `rm_cheb_barycentric_derivative_first` | `values`, `x`, `out` | Scalar derivative; 1 to MAX_LEN values. |
| `rm_cheb_series_extrema` | `interval`, `coeffs`, `work`, `out` | out.len is 4: min location, min value, max location, max value. Work needs coeffs.len + d*d + 2*d, where d is the trimmed degree, at most MAX_ORDER. |
| `rm_cheb_series_quotient` | `a`, `b`, `coeffs`, `work` | Samples a/b; coeffs.len is n, 1 to MAX_LEN; work needs 2*n. A zero denominator gives InvalidInput at b. |
| `rm_cheb_series_compose` | `f`, `g`, `coeffs`, `work` | Samples f(g(x)); the same output and work rules apply. g must stay in [-1, 1]. |

For composition, core fields `a` and `b` select C arguments `f` and `g`.
