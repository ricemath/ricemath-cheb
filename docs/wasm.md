# WebAssembly module and JavaScript wrapper

The module is a thin layer over the Rust crate.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports, points, Clenshaw, transforms, barycentric | done |
| 2 | Calculus, algebra, eigenvalues, roots, host callback | done |
| 3 | JavaScript wrapper wasm/js/ with types | done |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 5 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/cheb
```

Use Node 22 or later. The package is an ES module only.
The npm page is https://www.npmjs.com/package/@ricemath/cheb.

## Build

The owner installs the target once:

```sh
rustup target add wasm32-unknown-unknown
```

The gate does not install the target. Build the module from the repository root:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-cheb-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_cheb_wasm.wasm`.
This build needs no wasm-bindgen, wasm-pack, or npm.

## Module ABI

All addresses are unsigned 32-bit byte offsets in exported `memory`. Text ends with a zero byte. Call `rm_cheb_wasm_args(count)` to allocate and zero `count` f64 arguments. Write the arguments at its returned address. Call `rm_cheb_wasm_call(function)` for f64, or `rm_cheb_wasm_call_f32(function)` to round float inputs to f32. Both return an i32 status. Length inputs must be whole numbers from 0 to 16777216 before rounding. Read `rm_cheb_wasm_result_len()` f64 values at `rm_cheb_wasm_result_ptr()`. The f32 results convert exactly to f64. On failure, the result list is empty. Read the record at `rm_cheb_wasm_error_ptr()`. Copy results before the next call. Argument storage expires when a call starts or another argument list is allocated. Memory growth can detach a JavaScript buffer. Refresh memory views after any call that can allocate. Use one instance for one thread. A Rust panic traps with `WebAssembly.RuntimeError`. `rm_cheb_wasm_function_count()` returns 21. `rm_cheb_wasm_function_name(function)` returns its name address, or zero above 20. `rm_cheb_wasm_status_name(status)` returns a status name address. `rm_cheb_wasm_version()` returns the core version text address.

The record is `RmChebError` of this module: `expected: u64` at byte 0, `found: u64` at 8, `status: i32` at 16, `name: char[28]` at 20, and `reason: char[80]` at 48. Its size is 128 bytes. Numbers use little-endian byte order. Text is cut at 27 or 79 bytes and ends with zero. Success clears all fields. Core failures use `error_record`: invalid input sets name and reason; size failures set name, expected and found; an empty slice sets name; no convergence sets reason. Bad calls set status 100 and reason. All other fields remain zero. Statuses from `capi/` are 0 `ok`, 1 `invalid_input`, 2 `too_large`, 3 `length_mismatch`, 4 `slice_too_short`, 5 `empty_slice`, 6 `no_convergence`, 7 `null_pointer`, 8 `panic`, and 9 `unknown_error`. Status 100 is `bad_call`. Unknown status numbers have name `unknown`. Panics trap rather than return status 8 here.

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

## JavaScript wrapper

The ES module `wasm/js/cheb.js` exports `STATUS`, `ChebError`, and `load`. `wasm/js/cheb.d.ts` declares those exports and the type-only exports `Eigenvalues`, `Functions`, and `Cheb`. `wasm/js/package.json` is the npm package `@ricemath/cheb`. It has no dependencies and no scripts. `wasm/build-npm.sh` builds the module and copies it as `wasm/js/cheb.wasm` (git-ignored), with the licence files, into the package. `load()` with no argument loads that packaged `cheb.wasm`; `load(bytes)` loads a module that you give. The wrapper computes no number. Every number comes from the module.

`load(source)` instantiates `source` with the import object `{ env: { rm_cheb_host } }`. `source` is an `ArrayBuffer`, a typed array, or a `WebAssembly.Module`. The loaded object has exactly `version`, `exports`, `functionNames`, `testFunctionNames`, `testFunction`, `f64`, and `f32`. `version` is the text from `rm_cheb_wasm_version`. `exports` is `instance.exports`. `functionNames` is the frozen list of 21 names from `rm_cheb_wasm_function_count` and `rm_cheb_wasm_function_name`. The wrapper finds a function number by that name. It holds no table of numbers. `testFunctionNames` is the frozen list `const3`, `line`, `poly5`, `exp`, `runge`, `nearpole`, `abs`, `osc`, `nan`. `testFunction(name, type)` returns `(t) => rm_cheb_wasm_test_function(index, t)` when `type` is `"f64"`, or the `_f32` export when `type` is `"f32"`. `f64` and `f32` each have exactly `call` and the 21 members in the table.

`call(name, args, fn)` takes a name from `functionNames`. `args` follows the module ABI table and omits the handle. Pass `fn` for `from_fn` and `from_fn_adaptive` only. Another name, a missing `fn`, or an extra `fn` throws `ChebError` with status 100 and makes no call. `call` writes the arguments at the address from `rm_cheb_wasm_args`. It then calls `rm_cheb_wasm_call` or `rm_cheb_wasm_call_f32`. Each memory view is made after the export that returned the address. Status 0 returns a new `Float64Array`, a copy of the results. Another status throws `ChebError` from the record at `rm_cheb_wasm_error_ptr`.

| Member | Arguments | Result |
|---|---|---|
| call | name, args, fn | a copy of the result list |
| chebyshevPointsFirst | n | n points |
| chebyshevPointsSecond | n | n points |
| valuesToCoeffs | values | the same count of coefficients |
| coeffsToValues | coeffs | the same count of values |
| valuesFirstToCoeffs | values | the same count of coefficients |
| coeffsToValuesFirst | coeffs | the same count of values |
| barycentricWeightsFirst | n | n weights |
| barycentricWeightsSecond | n | n weights |
| derivative | a, b, coeffs | N coefficients |
| integral | a, b, coeffs | N + 1 coefficients |
| seriesAdd | x, y | max(length of x, length of y) coefficients |
| seriesMultiply | x, y, outLen | outLen coefficients |
| roots | a, b, coeffs | the roots |
| fromFn | fn, a, b, n | n coefficients |
| fromFnAdaptive | fn, a, b, tol, cap = 4097 | L coefficients |
| evalSeries | coeffs, x | one number |
| evalSeriesOn | a, b, coeffs, t | one number |
| barycentricEval | values, x | one number |
| barycentricEvalFirst | values, x | one number |
| definiteIntegral | a, b, coeffs | one number |
| hessenbergEigenvalues | h, n | `{ re, im }`, two lists of length n |

`fromFnAdaptive` sets both `coeffs_len` and `work_len` to `cap`. `seriesAdd` sends the length of `x` as `na`. `seriesMultiply` sends `outLen` and the length of `x` as `na`.

The wrapper keeps an array of JavaScript functions. A call with a function pushes it, puts its index first in the argument list as `handle`, and removes it in a `finally` block. Nested calls keep each outer function. `rm_cheb_host(handle, t)` returns `Number(fn(t))`. The wrapper reads `handle >>> 0`. An exception of `fn` is caught and kept, and the host returns `NaN`. The core then stops with status 1 and input `f`. After the call, the wrapper throws the kept exception and does not throw `ChebError`.

`ChebError` extends `Error`. The fields are `name` (`"ChebError"`), `status`, `code`, `input`, `reason`, `expected`, and `found`. `code` is the text of `rm_cheb_wasm_status_name`. `input` is the record field `name`, or `""`. `expected` and `found` are the two `u64` fields, read as `BigInt` and made into numbers. Text ends at its first 0 byte. The message is `` `${code} (status ${status})` ``. When `input` or `reason` is not empty, the message adds `: ` and those texts.

`f32` calls `rm_cheb_wasm_call_f32`. The module rounds each float argument to `f32`. Each result is an `f32` value. A callback gets and returns `f32` values: the sample is an `f32` widened to `f64`, and the module rounds the return value to `f32`.

## Use from Node

Run this ES module from the repository root after the build:

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/cheb.js";

const m = await load(readFileSync(
  "target/wasm32-unknown-unknown/release/ricemath_cheb_wasm.wasm",
));
const coeffs = m.f64.fromFn(t => 2 * t - 1, 0, 1, 2);
console.log(Array.from(coeffs));
```

The callback is a plain JavaScript function. The series of `2 t - 1` on
`[0, 1]` has coefficients `[0, 1]`.

## Rules

- Use one instance for one thread. Its arguments, results, and error record are mutable state.
- The only import is `env.rm_cheb_host`. `load` supplies it.
- A callback must return a number. A value that is not finite stops the routine
  with status 1 and input name `f`. The wrapper throws a callback exception again.
- The `f32` object rounds each float argument to f32 and returns f32 values.
  Lists use `Float64Array` storage, with each f32 value widened exactly to f64.
- A length argument must be a whole number from 0 to 16777216.
  Each routine also applies its own range checks.
- The core limits are `MAX_LEN = 4097` for series and transforms and
  `MAX_ORDER = 256` for the eigenvalue solver and root degree.
- A Rust panic is a `WebAssembly.RuntimeError`.
- `@ricemath/cheb` in `wasm/js/package.json` is published only by `.github/workflows/npm.yml` (tag `npm-v*`, npm trusted publishing, no token secret). `node --test wasm/tests/package.mjs` checks the `npm pack` tarball after `wasm/build-npm.sh`.
- A browser example page is not made yet.

## Tests and proof of equal bits

After the C library steps, `tools/gate.sh` builds the release module and runs Node checks. It skips these checks if Node or the wasm target is absent.
`wasm/examples/fixture_results.rs` emits native results for both types. It uses the C replay input columns and unique point sets. It also checks successful `from_fn` coefficients against the fixture bound and probes empty and NaN left inputs for addition.
Each tab-separated record has `R`, type, routine, `file:row` (one-based), test function or `-`, argument bits without the handle, status, result bits or `-` on error, and error input or `-`. Each bit value has 16 hex digits. Lists use commas; an empty list is empty text. The final line is `END <count>`.
`wasm/tests/check-types.mjs` checks JavaScript exports, value declarations, interface members, and package fields. Output: `types check: 3 exports, 6 declarations, 29 members match`.
`wasm/tests/replay.mjs` checks the sole host import and compares status, error input, result count, and every result bit. It requires all 21 routines in each type and checks named wrapper members and the crate version. Output: `wasm replay: 4163 calls with equal bits (f64 2083, f32 2080), 17 wrapper checks`.
The checks use Node standard library modules only. No package install is needed.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) constructs, evaluates, and integrates
an adaptive series for `exp(t)`. It also finds roots, makes f32 points, constructs
a series with a JavaScript callback, and reads a `ChebError`.
The gate copies the built module to `target/wasm/` and runs:

```sh
node wasm/js/example.mjs target/wasm/ricemath_cheb_wasm.wasm
```

The gate compares the output with this block:

<!-- expected output of wasm/js/example.mjs -->
```text
adaptive: 11
value: 1.6487212707001278
integral: 1.7182818284590451
roots: -0.86602540378443871 0.86602540378443860
points: -1.00000000 -0.707106769 0.00000000 0.707106769 1.00000000
callback: 0 1
error: 5 empty_slice coeffs
```
