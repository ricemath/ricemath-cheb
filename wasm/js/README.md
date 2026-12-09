# @ricemath/cheb

This package calculates Chebyshev points, series, interpolation, quadrature and roots.
Every number comes from the packaged `cheb.wasm` file.
The JavaScript wrapper computes no number.

## Install

```sh
npm install @ricemath/cheb
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import { load } from "@ricemath/cheb";

// With no argument, load() reads cheb.wasm from the package folder.
const cheb = await load();
console.log(cheb.version); // 0.1.1
console.log(cheb.f64.evalSeries([1, 2, 3], 1)); // 6
console.log(Array.from(cheb.f64.chebyshevPointsSecond(3))); // [ -1, 0, 1 ]
const coeffs = cheb.f64.fromFn(Math.exp, -1, 1, 16);
console.log(cheb.f64.definiteIntegral(-1, 1, coeffs)); // 2.350402387287603
```

## Example (browser)

With no argument, `load()` finds `cheb.wasm` next to `cheb.js`.
Serve both files from the same folder.
A bundler can move the `.wasm` file. Then you give `load()` the file yourself.
Pass the bytes as an `ArrayBuffer` or a typed array.
You can also pass a `WebAssembly.Module`.

```js
import { load } from "@ricemath/cheb";

const bytes = await (await fetch("/assets/cheb.wasm")).arrayBuffer();
const cheb = await load(bytes);
// Or: const cheb = await load(await WebAssembly.compileStreaming(fetch("/assets/cheb.wasm")));
```

## Functions

`load()` returns an object with two sets of the same functions: `f64` and `f32`.
The names below are members of `cheb.f64` and `cheb.f32`.

| Function or group | Use |
|---|---|
| `call(name, args, fn?)` | Call a routine by name. |
| `chebyshevPointsFirst`, `chebyshevPointsSecond` | Chebyshev points of the first and second kind. |
| `valuesToCoeffs`, `coeffsToValues` | Transform between values and coefficients (second kind). |
| `valuesFirstToCoeffs`, `coeffsToValuesFirst` | Transform between values and coefficients (first kind). |
| `barycentricWeightsFirst`, `barycentricWeightsSecond` | Barycentric weights. |
| `barycentricEval`, `barycentricEvalFirst` | Barycentric interpolation. |
| `barycentricDerivative`, `barycentricDerivativeFirst` | Derivative from barycentric data. |
| `evalSeries`, `evalSeriesOn` | Clenshaw evaluation on `[-1, 1]` or on `[a, b]`. |
| `derivative`, `derivativeAt`, `derivativeN` | Derivative of a series. |
| `integral`, `integralBetween`, `definiteIntegral` | Integral of a series. |
| `seriesMultiplyX`, `seriesAdd`, `seriesMultiply`, `seriesQuotient`, `seriesCompose` | Series algebra. |
| `seriesFromMonomial`, `seriesToMonomial` | Convert between monomial and Chebyshev series. |
| `seriesExtrema`, `roots` | Extrema and roots of a series. |
| `clenshawCurtisWeights`, `fejerWeights` | Quadrature weights. |
| `fromFn`, `fromFnAdaptive` | Build a series from a JavaScript function. |
| `hessenbergEigenvalues` | Eigenvalues of a Hessenberg matrix, as `{ re, im }`. |

The object also has `version`, `exports`, `functionNames`, `testFunctionNames` and `testFunction`.
The file `cheb.d.ts` gives the type of each function.

## Errors

A failed call throws `ChebError`. It extends `Error`.
Its fields are `status`, `code`, `input`, `reason`, `expected` and `found`.
`STATUS` maps each code name to its number.

| Status | Code |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `too_large` |
| 3 | `length_mismatch` |
| 4 | `slice_too_short` |
| 5 | `empty_slice` |
| 6 | `no_convergence` |
| 7 | `null_pointer` |
| 8 | `panic` |
| 9 | `unknown_error` |
| 100 | `bad_call` |

Status 100 means a wrong call, for example an unknown name or a length that is not a whole number.
A Rust panic is a `WebAssembly.RuntimeError`.

## Numbers and accuracy

Every argument and every result is a JavaScript number (`f64`).
Lists are `Float64Array` or array-like lists of numbers.
The `f32` functions round each float argument to `f32` and return `f32` values stored as `f64`.
Lengths must be whole numbers from 0 to 16777216.
The intervals `[a, b]` use the units of your own variable. The functions add no unit.
Each result has the bits of the Rust result of the same call.
Use one instance for one thread.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
