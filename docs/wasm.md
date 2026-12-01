# WebAssembly module and JavaScript wrapper

The module is a thin layer over the Rust crate.
It is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports, points, Clenshaw, transforms, barycentric | done |
| 2 | Calculus, algebra, eigenvalues, roots, host callback | planned |
| 3 | JavaScript wrapper wasm/js/ with types | planned |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 5 | Document, Node example, README | planned |

## Module ABI

All addresses are unsigned 32-bit byte offsets in exported `memory`. Text ends with a zero byte.
Call `rm_cheb_wasm_args(count)` to allocate and zero `count` f64 arguments. Write the arguments at its returned address.
Call `rm_cheb_wasm_call(function)` for f64, or `rm_cheb_wasm_call_f32(function)` to round float inputs to f32.
Both return an i32 status. Length inputs must be whole numbers from 0 to 16777216 before rounding.
Read `rm_cheb_wasm_result_len()` f64 values at `rm_cheb_wasm_result_ptr()`. The f32 results convert exactly to f64.
On failure, the result list is empty. Read the record at `rm_cheb_wasm_error_ptr()`.
Copy results before the next call. Argument storage expires when a call starts or another argument list is allocated.
Memory growth can detach a JavaScript buffer. Refresh memory views after any call that can allocate.
Use one instance for one thread. A Rust panic traps with `WebAssembly.RuntimeError`.
`rm_cheb_wasm_function_count()` returns 21. `rm_cheb_wasm_function_name(function)` returns its name address, or zero above 20.
`rm_cheb_wasm_status_name(status)` returns a status name address. `rm_cheb_wasm_version()` returns the core version text address.

The record is `RmChebError` from `capi/`: `expected: u64` at byte 0, `found: u64` at 8,
`status: i32` at 16, `name: char[28]` at 20, and `reason: char[80]` at 48. Its size is 128 bytes.
Numbers use little-endian byte order. Text is cut at 27 or 79 bytes and ends with zero.
Success clears all fields. Core failures use `error_record`: invalid input sets name and reason;
size failures set name, expected and found; an empty slice sets name; no convergence sets reason.
Bad calls set status 100 and reason. All other fields remain zero.
Statuses from `capi/` are 0 `ok`, 1 `invalid_input`, 2 `too_large`, 3 `length_mismatch`,
4 `slice_too_short`, 5 `empty_slice`, 6 `no_convergence`, 7 `null_pointer`, 8 `panic`, and 9 `unknown_error`.
Status 100 is `bad_call`. Unknown status numbers have name `unknown`. Panics trap rather than return status 8 here.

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
| 12 | derivative | planned | bad_call |
| 13 | integral | planned | bad_call |
| 14 | definite_integral | planned | bad_call |
| 15 | series_add | planned | bad_call |
| 16 | series_multiply | planned | bad_call |
| 17 | hessenberg_eigenvalues | planned | bad_call |
| 18 | roots | planned | bad_call |
| 19 | from_fn | planned | bad_call |
| 20 | from_fn_adaptive | planned | bad_call |
