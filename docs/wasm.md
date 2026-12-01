# WebAssembly module and JavaScript wrapper

The module is a thin layer over the Rust crate. It is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports, points, Clenshaw, transforms, barycentric | done |
| 2 | Calculus, algebra, eigenvalues, roots, host callback | done |
| 3 | JavaScript wrapper wasm/js/ with types | planned |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 5 | Document, Node example, README | planned |

## Module ABI

All addresses are unsigned 32-bit byte offsets in exported `memory`. Text ends with a zero byte. Call `rm_cheb_wasm_args(count)` to allocate and zero `count` f64 arguments. Write the arguments at its returned address. Call `rm_cheb_wasm_call(function)` for f64, or `rm_cheb_wasm_call_f32(function)` to round float inputs to f32. Both return an i32 status. Length inputs must be whole numbers from 0 to 16777216 before rounding. Read `rm_cheb_wasm_result_len()` f64 values at `rm_cheb_wasm_result_ptr()`. The f32 results convert exactly to f64. On failure, the result list is empty. Read the record at `rm_cheb_wasm_error_ptr()`. Copy results before the next call. Argument storage expires when a call starts or another argument list is allocated. Memory growth can detach a JavaScript buffer. Refresh memory views after any call that can allocate. Use one instance for one thread. A Rust panic traps with `WebAssembly.RuntimeError`. `rm_cheb_wasm_function_count()` returns 21. `rm_cheb_wasm_function_name(function)` returns its name address, or zero above 20. `rm_cheb_wasm_status_name(status)` returns a status name address. `rm_cheb_wasm_version()` returns the core version text address.

The record is `RmChebError` from `capi/`: `expected: u64` at byte 0, `found: u64` at 8, `status: i32` at 16, `name: char[28]` at 20, and `reason: char[80]` at 48. Its size is 128 bytes. Numbers use little-endian byte order. Text is cut at 27 or 79 bytes and ends with zero. Success clears all fields. Core failures use `error_record`: invalid input sets name and reason; size failures set name, expected and found; an empty slice sets name; no convergence sets reason. Bad calls set status 100 and reason. All other fields remain zero. Statuses from `capi/` are 0 `ok`, 1 `invalid_input`, 2 `too_large`, 3 `length_mismatch`, 4 `slice_too_short`, 5 `empty_slice`, 6 `no_convergence`, 7 `null_pointer`, 8 `panic`, and 9 `unknown_error`. Status 100 is `bad_call`. Unknown status numbers have name `unknown`. Panics trap rather than return status 8 here.

| Number | Function | Argument list | Result list |
|---|---|---|---|
| 0 | chebyshev_points_first | n | n points |
| 1 | chebyshev_points_second | n | n points |
| 2 | eval_series | x, c... | one value |
| 3 | eval_series_on | a, b, t, c... | one value |
| 4 | values_to_coeffs | values... | same count of coefficients |
| 5 | coeffs_to_values | c... | same count of values |
| 6 | values_first_to_coeffs | values... | same count of coefficients |
| 7 | coeffs_to_values_first | c... | same count of values |
| 8 | barycentric_weights_first | n | n weights |
| 9 | barycentric_weights_second | n | n weights |
| 10 | barycentric_eval | x, values... | one value |
| 11 | barycentric_eval_first | x, values... | one value |
| 12 | derivative | a, b, c... | N coefficients |
| 13 | integral | a, b, c... | N + 1 coefficients |
| 14 | definite_integral | a, b, c... | one value |
| 15 | series_add | na, a..., b... | max(na, nb) coefficients |
| 16 | series_multiply | out_len, na, a..., b... | out_len coefficients |
| 17 | hessenberg_eigenvalues | n, h... | n real parts, then n imaginary parts |
| 18 | roots | a, b, c... | roots, with length equal to the count |
| 19 | from_fn | handle, a, b, n | n coefficients |
| 20 | from_fn_adaptive | handle, a, b, tol, coeffs_len, work_len | L coefficients |

The only import is `env.rm_cheb_host(handle: u32, t: f64) -> f64`. The host calls the JavaScript function with that handle at `t`. JavaScript receives the handle as a signed i32; use `handle >>> 0` to read it as unsigned. Calls 19 and 20 use this import. In f32 mode, the core sample point is widened to f64 for the host call, then the return value is rounded to f32.

Length inputs must be whole numbers in `0..=16777216`. A handle must be a whole number in `0..=4294967295`. These checks use the original f64 arguments. Invalid integer inputs and `na` above the remaining list length give `bad_call`. A core error leaves an empty result list.

For calls 12 to 14 and 18, `a, b` are the interval endpoints and `N` is the coefficient count. For calls 15 and 16, `na` values belong to the first series; the rest belong to the second. Call 17 passes the matrix slice as given, in row order. Call 18 uses `dd = min(N.saturating_sub(1), 256)`, output space of `max(dd, 1)`, and work space of `max(dd * dd + 2 * dd, 1)`. Calls 19 and 20 allocate the requested coefficient and work lengths; call 19 uses `n` for both.

The exports `rm_cheb_wasm_test_function(index: u32, t: f64) -> f64` and `rm_cheb_wasm_test_function_f32(index: u32, t: f32) -> f32` evaluate the fixture test functions with the core math. Indices 0 to 8 name `const3`, `line`, `poly5`, `exp`, `runge`, `nearpole`, `abs`, `osc`, and `nan`. Unknown indices return NaN.

A host callback may call the test function exports or a call export again. The outer call holds no state borrow while the core runs. The inner call sets the result list; the outer call replaces it when it ends.
