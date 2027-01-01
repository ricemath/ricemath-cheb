# @ricemath/cheb, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

This package runs the library in JavaScript and TypeScript. A WebAssembly file, `cheb.wasm`, does all the math. The JavaScript wrapper computes no number.

## Install

```sh
npm install @ricemath/cheb
```

- Release: `@ricemath/cheb` 0.1.1 on npm (2026-12-12).
- Node 22 or later, or a browser with WebAssembly. The package works on every platform that runs these.
- The package is an ES module only. It has no `require` entry. TypeScript types come in `cheb.d.ts`.

Import line:

```js
import { load, ChebError, STATUS } from "@ricemath/cheb";
```

In Node, use `load()`:

```js
import { load } from "@ricemath/cheb";

const cheb = await load(); // with no argument, load() reads cheb.wasm from the package folder
console.log(cheb.version);
```

```text
0.1.2
```

In a browser, serve `cheb.js` and `cheb.wasm` from the same folder. Then `load()` finds the file.
A bundler can move the `.wasm` file. Then give `load()` the bytes (an `ArrayBuffer` or a typed array) or a `WebAssembly.Module`.

```js
import { load } from "@ricemath/cheb";

const bytes = await (await fetch("/assets/cheb.wasm")).arrayBuffer();
const cheb = await load(bytes);
// Or: const cheb = await load(await WebAssembly.compileStreaming(fetch("/assets/cheb.wasm")));
```

## Quick start

A complete program that gets a result: it builds a series for `exp(t)` on [-1, 1], reads it at 0.5 and finds the area.

```js
import { load } from "@ricemath/cheb";

const cheb = await load();
const coeffs = cheb.f64.fromFn(Math.exp, -1, 1, 16);
console.log(cheb.f64.evalSeries(coeffs, 0.5));
console.log(cheb.f64.definiteIntegral(-1, 1, coeffs));
```

```text
1.6487212707001289
2.350402387287603
```

A complete program that shows an error: an empty series is not valid.

```js
import { ChebError, load } from "@ricemath/cheb";

const cheb = await load();
try {
  cheb.f64.evalSeries([], 0.3);
} catch (error) {
  if (!(error instanceof ChebError)) throw error;
  console.log(error.status, error.code);
}
```

```text
5 empty_slice
```

## Functions

`load()` returns an object with two sets of the same functions: `f64` (double precision) and `f32` (single precision).
The sections below show `cheb.f64`. Each function is also in `cheb.f32`, with the same arguments.
The object also has `version`, `exports`, `functionNames`, `testFunctionNames` and `testFunction(name, type)`.
`cheb.f64.call(name, args, fn?)` calls a routine by name. It is the low-level entry that the other functions use.
The file `cheb.d.ts` gives the type of each function.
Interval helpers of the Rust crate (`Interval::new` and the others) are not in this package: pass the ends `a` and `b` to each function.

| Function | Group |
|---|---|
| [`chebyshevPointsFirst`](#chebyshevpointsfirst) | Points |
| [`chebyshevPointsSecond`](#chebyshevpointssecond) | Points |
| [`valuesToCoeffs`](#valuestocoeffs) | Values and coefficients |
| [`coeffsToValues`](#coeffstovalues) | Values and coefficients |
| [`valuesFirstToCoeffs`](#valuesfirsttocoeffs) | Values and coefficients |
| [`coeffsToValuesFirst`](#coeffstovaluesfirst) | Values and coefficients |
| [`evalSeries`](#evalseries) | Read a series |
| [`evalSeriesOn`](#evalserieson) | Read a series |
| [`barycentricWeightsFirst`](#barycentricweightsfirst) | Between points |
| [`barycentricWeightsSecond`](#barycentricweightssecond) | Between points |
| [`barycentricEval`](#barycentriceval) | Between points |
| [`barycentricEvalFirst`](#barycentricevalfirst) | Between points |
| [`fromFn`](#fromfn) | Build a series |
| [`fromFnAdaptive`](#fromfnadaptive) | Build a series |
| [`minimax`](#minimax) | Best polynomial |
| [`minimaxWeighted`](#minimaxweighted) | Best polynomial |
| [`minimaxWorkLen`](#minimaxworklen) | Best polynomial |
| [`derivative`](#derivative) | Slope and area |
| [`integral`](#integral) | Slope and area |
| [`definiteIntegral`](#definiteintegral) | Slope and area |
| [`seriesAdd`](#seriesadd) | Series algebra |
| [`seriesMultiply`](#seriesmultiply) | Series algebra |
| [`seriesMultiplyX`](#seriesmultiplyx) | Series algebra |
| [`seriesFromMonomial`](#seriesfrommonomial) | Series algebra |
| [`seriesToMonomial`](#seriestomonomial) | Series algebra |
| [`derivativeAt`](#derivativeat) | Slope and area |
| [`derivativeN`](#derivativen) | Slope and area |
| [`integralBetween`](#integralbetween) | Slope and area |
| [`clenshawCurtisWeights`](#clenshawcurtisweights) | Slope and area |
| [`fejerWeights`](#fejerweights) | Slope and area |
| [`barycentricDerivative`](#barycentricderivative) | Between points |
| [`barycentricDerivativeFirst`](#barycentricderivativefirst) | Between points |
| [`seriesExtrema`](#seriesextrema) | Roots and eigenvalues |
| [`seriesQuotient`](#seriesquotient) | Series algebra |
| [`seriesCompose`](#seriescompose) | Series algebra |
| [`roots`](#roots) | Roots and eigenvalues |
| [`hessenbergEigenvalues`](#hessenbergeigenvalues) | Roots and eigenvalues |

Each example below uses `cheb` from the quick start and prints its result with `console.log`.

### `chebyshevPointsFirst`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `cheb.f64.chebyshevPointsFirst(n)`. Single precision: `cheb.f32.chebyshevPointsFirst(n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n points, unit your variable, in the range -1 to 1.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.chebyshevPointsFirst(4)));
```

```text
[
  -0.9238795325112867,
  -0.3826834323650898,
  0.3826834323650898,
  0.9238795325112867
]
```

- **Method:** Point k of n is cos((2k+1)π/(2n)), the first-kind Chebyshev points.

### `chebyshevPointsSecond`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `cheb.f64.chebyshevPointsSecond(n)`. Single precision: `cheb.f32.chebyshevPointsSecond(n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n points, unit your variable, in the range -1 to 1, with both ends.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.chebyshevPointsSecond(5)));
```

```text
[ -1, -0.7071067811865475, 0, 0.7071067811865475, 1 ]
```

- **Method:** Point k of n is cos(kπ/(n-1)), the second-kind Chebyshev points.

### `valuesToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `cheb.f64.valuesToCoeffs(values)`. Single precision: `cheb.f32.valuesToCoeffs(values)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `number[]` or `Float64Array` | function value | the readings at the second-kind points | 1 to 4097 numbers |

- **Result:** `Float64Array`, same length as the input: the series numbers.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.valuesToCoeffs([1, 2, 3])));
```

```text
[ 2, 0.9999999999999999, 0 ]
```

- **Method:** A discrete cosine transform between the readings at the second-kind points and the Chebyshev coefficients.

### `valuesToCoeffsFast`

- **In plain words:** The same job as `valuesToCoeffs`, done with a fast cosine transform. Use it for long lists. It accepts lists above 4097 numbers.
- **Call:** `cheb.f64.valuesToCoeffsFast(values)`. Single precision: `cheb.f32.valuesToCoeffsFast(values)`.
- **Inputs:** `values` (`number[]` or `Float64Array`, function value): the readings at the second-kind points.
- **Result:** `Float64Array`, same length as the input: the series numbers. They can differ from `valuesToCoeffs` in the last bits.
- **Errors:** `ChebError`, with the same causes as `valuesToCoeffs`.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.valuesToCoeffsFast([1, 2, 3])));
```

```text
[ 2, 1, 0 ]
```

- **Method:** A fast cosine transform between the readings and the Chebyshev coefficients.

### `valuesFirstToCoeffsFast`

- **In plain words:** The same job as `valuesFirstToCoeffs`, done with a fast cosine transform. The samples come from the first-kind points.
- **Call:** `cheb.f64.valuesFirstToCoeffsFast(values)`. Single precision: `cheb.f32.valuesFirstToCoeffsFast(values)`.
- **Inputs:** `values` (`number[]` or `Float64Array`, function value): the readings at the first-kind points.
- **Result:** `Float64Array`, same length as the input: the series numbers.
- **Errors:** `ChebError`, with the same causes as `valuesToCoeffs`.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.valuesFirstToCoeffsFast([1, 2, 3])));
```

```text
[ 2, 1.1547005383792512, -3.1456319031046123e-16 ]
```

- **Method:** A fast cosine transform at the first-kind points.

### `coeffsToValuesFast`

- **In plain words:** The same job as `coeffsToValues`, done with a fast cosine transform.
- **Call:** `cheb.f64.coeffsToValuesFast(coeffs)`. Single precision: `cheb.f32.coeffsToValuesFast(coeffs)`.
- **Inputs:** `coeffs` (`number[]` or `Float64Array`, unit of the function): the series numbers.
- **Result:** `Float64Array`, same length as the input: the readings at the second-kind points.
- **Errors:** `ChebError`, with the same causes as `valuesToCoeffs`.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.coeffsToValuesFast([2, 1, 0])));
```

```text
[ 1, 2, 3 ]
```

- **Method:** A fast cosine transform between the Chebyshev coefficients and the readings.

### `coeffsToValuesFirstFast`

- **In plain words:** The same job as `coeffsToValuesFirst`, done with a fast cosine transform. The readings are at the first-kind points.
- **Call:** `cheb.f64.coeffsToValuesFirstFast(coeffs)`. Single precision: `cheb.f32.coeffsToValuesFirstFast(coeffs)`.
- **Inputs:** `coeffs` (`number[]` or `Float64Array`, unit of the function): the series numbers.
- **Result:** `Float64Array`, same length as the input: the readings at the first-kind points.
- **Errors:** `ChebError`, with the same causes as `valuesToCoeffs`.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.coeffsToValuesFirstFast([1, 2, 3])));
```

```text
[ 0.7679491924311229, -2.0000000000000004, 4.232050807568876 ]
```

- **Method:** A fast cosine transform at the first-kind points.

### `fastWorkLen`

- **In plain words:** Tells how many numbers of work space the fast transforms need for n samples.
- **Call:** `cheb.f64.fastWorkLen(n)`.
- **Inputs:** `n` (`number`, count): the number of samples, a whole number.
- **Result:** `number`: the length of the work space.
- **Errors:** `ChebError` for a count that is not valid for the transform.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.fastWorkLen(8));
```

```text
160
```

- **Method:** The size of the tables of the fast transform for n samples.

### `amplitudePhase`

- **In plain words:** Turns a complex number and its uncertainties into the amplitude and the phase, each with its standard uncertainty. The errors of the real and the imaginary part are independent.
- **Call:** `cheb.f64.amplitudePhase(re, reStd, im, imStd)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `number` | unit of the value | real part | finite |
| `reStd` | `number` | unit of the value | standard uncertainty of the real part | finite, not negative |
| `im` | `number` | unit of the value | imaginary part | finite |
| `imStd` | `number` | unit of the value | standard uncertainty of the imaginary part | finite, not negative |

- **Result:** an object `{ amp, ampStd, phase, phaseStd }`. The phase is in radians.
- **Errors:** `ChebError` with input `std_dev` for a negative or non-finite uncertainty. A value that is zero within its uncertainty has no phase: the call throws an error and gives no number.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.amplitudePhase(3, 0.1, 4, 0.1));
```

```text
{ amp: 5, ampStd: 0.1, phase: 0.9272952180016123, phaseStd: 0.02 }
```

- **Method:** First-derivative propagation of the two independent uncertainties.

### `coeffsToValues`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `cheb.f64.coeffsToValues(coeffs)`. Single precision: `cheb.f32.coeffsToValues(coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array`, same length as the input: the readings at the second-kind points.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.coeffsToValues([1, 2, 3])));
```

```text
[ 2, -2, 6 ]
```

- **Method:** A discrete cosine transform between the readings at the second-kind points and the Chebyshev coefficients.

### `valuesFirstToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `cheb.f64.valuesFirstToCoeffs(values)`. Single precision: `cheb.f32.valuesFirstToCoeffs(values)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `number[]` or `Float64Array` | function value | the readings at the first-kind points | 1 to 4097 numbers |

- **Result:** `Float64Array`, same length as the input: the series numbers.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.valuesFirstToCoeffs([1, 2, 3])));
```

```text
[ 2, 1.1547005383792515, 2.9605947323337506e-16 ]
```

- **Method:** A discrete cosine transform between the readings at the first-kind points and the Chebyshev coefficients.

### `coeffsToValuesFirst`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `cheb.f64.coeffsToValuesFirst(coeffs)`. Single precision: `cheb.f32.coeffsToValuesFirst(coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array`, same length as the input: the readings at the first-kind points.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.coeffsToValuesFirst([1, 2, 3])));
```

```text
[ 0.7679491924311228, -2, 4.232050807568877 ]
```

- **Method:** A discrete cosine transform between the readings at the first-kind points and the Chebyshev coefficients.

### `evalSeries`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `cheb.f64.evalSeries(coeffs, x)`. Single precision: `cheb.f32.evalSeries(coeffs, x)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |
| `x` | number | your variable | the point | finite, normally -1 to 1 |

- **Result:** `number`, unit function value.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.evalSeries([1, 2, 3], 1));
```

```text
6
```

- **Method:** The Clenshaw recurrence.

### `evalSeriesOn`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `cheb.f64.evalSeriesOn(a, b, coeffs, t)`. Single precision: `cheb.f32.evalSeriesOn(a, b, coeffs, t)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |
| `t` | number | your variable | the point | finite, normally a to b |

- **Result:** `number`, unit function value.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.evalSeriesOn(0, 2, [1, 2, 3], 1));
```

```text
-2
```

- **Method:** Moves t to the range -1 to 1, then uses the Clenshaw recurrence.

### `barycentricWeightsFirst`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `cheb.f64.barycentricWeightsFirst(n)`. Single precision: `cheb.f32.barycentricWeightsFirst(n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n weights.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.barycentricWeightsFirst(4)));
```

```text
[
  0.3826834323650898,
  -0.9238795325112867,
  0.9238795325112867,
  -0.3826834323650899
]
```

- **Method:** The weights of the barycentric formula for the first-kind points.

### `barycentricWeightsSecond`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `cheb.f64.barycentricWeightsSecond(n)`. Single precision: `cheb.f32.barycentricWeightsSecond(n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n weights.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.barycentricWeightsSecond(4)));
```

```text
[ 0.5, -1, 1, -0.5 ]
```

- **Method:** The weights of the barycentric formula for the second-kind points.

### `barycentricEval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `cheb.f64.barycentricEval(values, x)`. Single precision: `cheb.f32.barycentricEval(values, x)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `number[]` or `Float64Array` | function value | the readings at the second-kind points | 1 to 4097 numbers |
| `x` | number | range -1 to 1 | the point | finite, normally -1 to 1 |

- **Result:** `number`, unit function value.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.barycentricEval([1, 2, 3], 0.5));
```

```text
2.4999999999999996
```

- **Method:** The barycentric interpolation formula.

### `barycentricEvalFirst`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `cheb.f64.barycentricEvalFirst(values, x)`. Single precision: `cheb.f32.barycentricEvalFirst(values, x)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `number[]` or `Float64Array` | function value | the readings at the first-kind points | 1 to 4097 numbers |
| `x` | number | range -1 to 1 | the point | finite, normally -1 to 1 |

- **Result:** `number`, unit function value.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.barycentricEvalFirst([1, 2, 3], 0.5));
```

```text
2.5773502691896257
```

- **Method:** The barycentric interpolation formula.

### `fromFn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `cheb.f64.fromFn(fn, a, b, n)`. Single precision: `cheb.f32.fromFn(fn, a, b, n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fn` | `(t: number) => number` | your variable in, function value out | the function to sample | must return a finite number |
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `n` | number | count | how many series numbers | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n series numbers.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `invalid_input`: the function returns NaN or infinite. Fix the function so that it returns finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.fromFn(Math.exp, 0, 1, 4)));
```

```text
[
  1.7533887825099796,
  0.8504188094613256,
  0.10575213171954252,
  0.008722104768196385
]
```

- **Method:** Reads the function at the second-kind points of the interval, then transforms the readings to series numbers.

### `fromFnAdaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `cheb.f64.fromFnAdaptive(fn, a, b, tol, cap = 4097)`. Single precision: `cheb.f32.fromFnAdaptive(fn, a, b, tol, cap = 4097)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fn` | `(t: number) => number` | your variable in, function value out | the function to sample | must return a finite number |
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `tol` | number | same unit as the function | the error that you accept | finite, 0 < tol < 1 |
| `cap` | number | count | most series numbers to try | optional, default 4097, 1 to 4097 |

- **Result:** `Float64Array`: the series numbers, with trailing numbers below the tolerance removed.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `invalid_input`: the function returns NaN or infinite. Fix the function so that it returns finite numbers.
  - `no_convergence`: the series is not resolved at the largest size. Give a looser `tol`, a larger `cap`, or a smoother function.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.fromFnAdaptive(cheb.testFunction("exp", "f64"), 0, 1, 1e-14, 65).length);
```

```text
11
```

- **Method:** Tries 17, 33, 65 and more points. It stops when the last numbers fall below the tolerance, then removes them.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `cheb.f64.derivative(a, b, coeffs)`. Single precision: `cheb.f32.derivative(a, b, coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array`, same length as `coeffs`: the series of the slope.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.derivative(0, 2, [1, 2, 3])));
```

```text
[ 2, 12, 0 ]
```

- **Method:** The recurrence for the derivative of a Chebyshev series, scaled to the interval.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `cheb.f64.integral(a, b, coeffs)`. Single precision: `cheb.f32.integral(a, b, coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array`, one number longer than `coeffs`: the running-area series.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.integral(0, 2, [1, 2, 3])));
```

```text
[ -0.5, -0.5, 0.5, 0.5 ]
```

- **Method:** The recurrence for the integral of a Chebyshev series, scaled to the interval. The area is zero at the left end.

### `definiteIntegral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `cheb.f64.definiteIntegral(a, b, coeffs)`. Single precision: `cheb.f32.definiteIntegral(a, b, coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `number`, unit: function value times your variable.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.definiteIntegral(0, 2, [1, 2, 3]));
```

```text
0
```

- **Method:** The integral of each Chebyshev term has a closed form. The function sums them.

### `seriesAdd`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `cheb.f64.seriesAdd(x, y)`. Single precision: `cheb.f32.seriesAdd(x, y)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or `Float64Array` | function value | the first series | 1 to 4097 numbers |
| `y` | `number[]` or `Float64Array` | function value | the second series | 1 to 4097 numbers |

- **Result:** `Float64Array`, as long as the longer input.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesAdd([1, 2, 3], [10, 20])));
```

```text
[ 11, 22, 3 ]
```

- **Method:** Adds the series numbers of the same order.

### `seriesMultiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `cheb.f64.seriesMultiply(x, y, outLen)`. Single precision: `cheb.f32.seriesMultiply(x, y, outLen)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number[]` or `Float64Array` | function value | the first series | 1 to 4097 numbers |
| `y` | `number[]` or `Float64Array` | function value | the second series | 1 to 4097 numbers |
| `outLen` | number | count | how many numbers of the product to keep | whole number, 1 to 4097 |

- **Result:** `Float64Array` of `outLen` numbers: the product, cut to that length.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesMultiply([1, 2], [3, 4], 3)));
```

```text
[ 7, 10, 4 ]
```

- **Method:** The product of two Chebyshev series, with the rule T_i T_j = (T_(i+j) + T_|i-j|)/2.

### `seriesMultiplyX`

- **In plain words:** Multiplies a series by x. Use it to build a series term by term. The result has one more number than the input.
- **Call:** `cheb.f64.seriesMultiplyX(coeffs)`. Single precision: `cheb.f32.seriesMultiplyX(coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array`, one number longer than `coeffs`.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesMultiplyX([1, 2, 3])));
```

```text
[ 1, 2.5, 1, 1.5 ]
```

- **Method:** Uses x T_k = (T_(k+1) + T_(k-1))/2.

### `seriesFromMonomial`

- **In plain words:** Turns the numbers of an ordinary polynomial (1, x, x squared, and so on) into the numbers of the same curve as a Chebyshev series.
- **Call:** `cheb.f64.seriesFromMonomial(a)`. Single precision: `cheb.f32.seriesFromMonomial(a)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` or `Float64Array` | function value | polynomial numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array`, same length as the input.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesFromMonomial([1, 2, 3])));
```

```text
[ 2.5, 2, 1.5 ]
```

- **Method:** Rewrites each power of x as a sum of Chebyshev terms and adds them.

### `seriesToMonomial`

- **In plain words:** Turns the numbers of a Chebyshev series into the numbers of the same curve as an ordinary polynomial (1, x, x squared, and so on).
- **Call:** `cheb.f64.seriesToMonomial(coeffs)`. Single precision: `cheb.f32.seriesToMonomial(coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array`, same length as `coeffs`: polynomial numbers, order 0 first.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesToMonomial([1, 2, 3])));
```

```text
[ -2, 2, 6 ]
```

- **Method:** Rewrites each Chebyshev term as a sum of powers of x and adds them.

### `derivativeAt`

- **In plain words:** Tells you the slope of a curve at one point of your own interval. Use it when you need the slope at one place, not a whole series.
- **Call:** `cheb.f64.derivativeAt(a, b, coeffs, t)`. Single precision: `cheb.f32.derivativeAt(a, b, coeffs, t)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |
| `t` | number | your variable | the point | finite |

- **Result:** `number`, unit: function value per your variable.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.derivativeAt(0, 2, [1, 2, 3], 1));
```

```text
2
```

- **Method:** Takes the derivative series, then reads it at t with the Clenshaw recurrence.

### `derivativeN`

- **In plain words:** Gives you the series of the m-th slope of a curve. Use it for the second slope (how fast the slope changes) and higher ones.
- **Call:** `cheb.f64.derivativeN(a, b, coeffs, m)`. Single precision: `cheb.f32.derivativeN(a, b, coeffs, m)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |
| `m` | number | count | which derivative | whole number, 0 to 256 |

- **Result:** `Float64Array`, same length as `coeffs`: the series of the m-th derivative.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.derivativeN(0, 2, [1, 2, 3], 2)));
```

```text
[ 12, 0, 0 ]
```

- **Method:** Takes the derivative series m times.

### `integralBetween`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the interval.
- **Call:** `cheb.f64.integralBetween(a, b, coeffs, u, v)`. Single precision: `cheb.f32.integralBetween(a, b, coeffs, u, v)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |
| `u` | number | your variable | start of the part | finite |
| `v` | number | your variable | end of the part | finite |

- **Result:** `number`, unit: function value times your variable.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.integralBetween(0, 2, [1, 2, 3], 0, 1));
```

```text
-1
```

- **Method:** Builds the integral series, reads it at v and at u, and subtracts.

### `clenshawCurtisWeights`

- **In plain words:** Gives you the fixed weights of the Clenshaw-Curtis area rule for n points. Multiply them with n readings and add to get the area under a curve on the range -1 to 1.
- **Call:** `cheb.f64.clenshawCurtisWeights(n)`. Single precision: `cheb.f32.clenshawCurtisWeights(n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n weights.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.clenshawCurtisWeights(4)));
```

```text
[
  0.11111111111111112,
  0.8888888888888887,
  0.8888888888888887,
  0.11111111111111112
]
```

- **Method:** The weights of the Clenshaw-Curtis rule.

### `fejerWeights`

- **In plain words:** Gives you the fixed weights of the Fejér area rule for n points. Multiply them with n readings and add to get the area under a curve on the range -1 to 1.
- **Call:** `cheb.f64.fejerWeights(n)`. Single precision: `cheb.f32.fejerWeights(n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n weights.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.fejerWeights(4)));
```

```text
[
  0.26429773960448416,
  0.7357022603955158,
  0.7357022603955158,
  0.26429773960448416
]
```

- **Method:** The weights of the Fejér rule.

### `barycentricDerivative`

- **In plain words:** Tells you the slope of a curve at one point, straight from readings at the second-kind points, with no series. The slope is for the range -1 to 1.
- **Call:** `cheb.f64.barycentricDerivative(values, x)`. Single precision: `cheb.f32.barycentricDerivative(values, x)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `number[]` or `Float64Array` | function value | the readings at the second-kind points | 1 to 4097 numbers |
| `x` | number | range -1 to 1 | the point | finite, normally -1 to 1 |

- **Result:** `number`, unit: function value per unit of the range -1 to 1.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.barycentricDerivative([1, 2, 3], 0.5));
```

```text
0.9999999999999997
```

- **Method:** The derivative of the barycentric interpolation formula.

### `barycentricDerivativeFirst`

- **In plain words:** Tells you the slope of a curve at one point, straight from readings at the first-kind points, with no series. The slope is for the range -1 to 1.
- **Call:** `cheb.f64.barycentricDerivativeFirst(values, x)`. Single precision: `cheb.f32.barycentricDerivativeFirst(values, x)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `number[]` or `Float64Array` | function value | the readings at the first-kind points | 1 to 4097 numbers |
| `x` | number | range -1 to 1 | the point | finite, normally -1 to 1 |

- **Result:** `number`, unit: function value per unit of the range -1 to 1.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.barycentricDerivativeFirst([1, 2, 3], 0.5));
```

```text
1.1547005383792517
```

- **Method:** The derivative of the barycentric interpolation formula.

### `seriesExtrema`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval. Use it to find the range of a function.
- **Call:** `cheb.f64.seriesExtrema(a, b, coeffs)`. Single precision: `cheb.f32.seriesExtrema(a, b, coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array` of 4 numbers: place of the minimum, minimum value, place of the maximum, maximum value.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesExtrema(-1, 1, [0, 0, 1])));
```

```text
[ 0, -1, -1, 1 ]
```

- **Method:** Compares the values at the ends with the values at the roots of the derivative.

### `seriesQuotient`

- **In plain words:** Divides one curve by another and gives you the series of the answer. Use it when you know both series and the second curve is never zero.
- **Call:** `cheb.f64.seriesQuotient(a, b, n)`. Single precision: `cheb.f32.seriesQuotient(a, b, n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number[]` or `Float64Array` | function value | series of the top curve | 1 to 4097 numbers |
| `b` | `number[]` or `Float64Array` | function value | series of the bottom curve | 1 to 4097 numbers |
| `n` | number | count | how many series numbers to return | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n series numbers.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `b` is zero at a sample point. Give a bottom series that is never zero.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesQuotient([2, 0, 0], [1, 0.5, 0], 3)));
```

```text
[ 2.3333333333333335, -1.3333333333333335, 0.3333333333333333 ]
```

- **Method:** Reads both series at the Chebyshev points, divides the readings and transforms the answer back to series numbers.

### `seriesCompose`

- **In plain words:** Puts one curve inside another: it gives you the series of f(g(x)). Use it when the output of one curve feeds the input of the next.
- **Call:** `cheb.f64.seriesCompose(f, g, n)`. Single precision: `cheb.f32.seriesCompose(f, g, n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `number[]` or `Float64Array` | function value | series of the outer curve | 1 to 4097 numbers |
| `g` | `number[]` or `Float64Array` | function value | series of the inner curve; its values must stay in the range -1 to 1 | 1 to 4097 numbers |
| `n` | number | count | how many series numbers to return | whole number, 1 to 4097 |

- **Result:** `Float64Array` of n series numbers.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `g` leaves the range -1 to 1. Scale `g` into the range -1 to 1.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.seriesCompose([0, 1], [0, 0.5], 3)));
```

```text
[ 0, 0.5, 0 ]
```

- **Method:** Reads g at the Chebyshev points, reads f at those values, and transforms the readings to series numbers.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `cheb.f64.roots(a, b, coeffs)`. Single precision: `cheb.f32.roots(a, b, coeffs)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `coeffs` | `number[]` or `Float64Array` | function value | the series numbers, order 0 first | 1 to 4097 numbers |

- **Result:** `Float64Array` of the roots, unit your variable. The length is the number of real roots on the interval.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `invalid_input`: `a` is not less than `b`, or an end is not finite. Give two finite ends with `a < b`.
  - `invalid_input`: the series is the zero series, or its degree after trailing zeros are removed is above 256. Give a series that is not zero and has degree 256 or less.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(Array.from(cheb.f64.roots(-1, 1, [-0.5, 0, 1])));
```

```text
[ -0.8660254037844387, 0.8660254037844386 ]
```

- **Method:** Finds the eigenvalues of the colleague matrix of the series.

### `hessenbergEigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `cheb.f64.hessenbergEigenvalues(h, n)`. Single precision: `cheb.f32.hessenbergEigenvalues(h, n)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `number[]` or `Float64Array` | none | the n by n table, row by row | n*n finite numbers; zeros below the first lower diagonal |
| `n` | number | count | the size of the table | whole number, 1 to 256 |

- **Result:** `{ re, im }`: two `Float64Array` of n numbers. The real parts and the imaginary parts.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `empty_slice`: a list has no numbers. Give at least one number.
  - `too_large`: a list or a count is longer than 4097. Use a shorter list.
  - `invalid_input`: a number is NaN or infinite. Give finite numbers.
  - `no_convergence`: the iteration did not converge. Give a looser `tol`, a larger `cap`, or a smoother function.
  - `bad_call` (status 100): a length is not a whole number, or a list holds a value that is not a number. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
const r = cheb.f64.hessenbergEigenvalues([2, 1, 0, 3], 2);
console.log(Array.from(r.re), Array.from(r.im));
```

```text
[ 2, 3 ] [ 0, 0 ]
```

- **Method:** The shifted QR iteration (Francis).

### `minimax`

- **In plain words:** Finds the polynomial of a given degree that is closest to a function, so that the largest error is as small as it can be (Remez method). Use it when the largest error matters more than the average.
- **Call:** `cheb.f64.minimax(fn, a, b, degree, tol = 1e-3, maxIter = 60)`. Single precision: `cheb.f32.minimax(...)` rounds each number argument to `f32` and gives `f32` values stored as `f64`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fn` | `(t: number) => number` | your variable in, function value out | the function to approximate | must return a finite number |
| `a` | number | your variable | left end of the interval | finite, a < b |
| `b` | number | your variable | right end of the interval | finite, a < b |
| `degree` | number | count | degree of the polynomial | whole number, 0 to 50 |
| `tol` | number | relative | stop when the largest error is at most (1 + tol) times the levelled error | finite, above 0 |
| `maxIter` | number | count | the largest number of exchange steps | whole number, 1 or more |

- **Result:** `{ coeffs, levelledError, maxError, iterations, status }`. `coeffs` is a `Float64Array` of degree + 1 series numbers on `[a, b]`. `levelledError` is a lower bound of the best error. `maxError` is the largest measured error. `status` is `"converged"` or `"rounding_limit"`.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `invalid_input`: `a` is not less than `b`, `tol` is not above 0, `maxIter` is 0, or the function returns a number that is not finite. Fix the input.
  - `too_large`: `degree` is above 50. Use a lower degree.
  - `no_convergence`: the exchange did not settle. Use a smoother function or a looser `tol`.
  - A callback that throws: the call stops and the same error comes out of the call. The error never crosses the WebAssembly call.
  - `bad_call` (status 100): a number that must be whole is not. Fix the call.
- **Example:** the example uses `cheb` from the quick start.

```js
const r = cheb.f64.minimax(Math.exp, -1, 1, 1, 1e-8);
console.log(r.coeffs[0].toFixed(6), r.coeffs[1].toFixed(6), r.levelledError.toFixed(6), r.status);
```

```text
1.264279 1.175201 0.278802 converged
```

- **Method:** The Remez exchange, started from the extreme points of a Chebyshev polynomial.

### `minimaxWeighted`

- **In plain words:** The same as `minimax`, with a weight `w(t)`. The largest value of `w(t)` times the error is made as small as possible. Use it for a relative error.
- **Call:** `cheb.f64.minimaxWeighted(fn, w, a, b, degree, tol = 1e-3, maxIter = 60)`. Single precision: `cheb.f32.minimaxWeighted(...)`.
- **Inputs:** the same as `minimax`, with `w` after `fn`: `(t: number) => number`, the weight, finite and above 0 on the interval.
- **Result:** the same as `minimax`, in the units of `w` times `fn`.
- **Errors:** a failed call throws `ChebError`. The causes:
  - `invalid_input`: `a` is not less than `b`, `tol` is not above 0, `maxIter` is 0, or the function returns a number that is not finite. Fix the input.
  - `too_large`: `degree` is above 50. Use a lower degree.
  - `no_convergence`: the exchange did not settle. Use a smoother function or a looser `tol`.
  - A callback that throws: the call stops and the same error comes out of the call. The error never crosses the WebAssembly call.
  - `bad_call` (status 100): a number that must be whole is not. Fix the call.
  - `invalid_input`: the weight is not finite or not above 0.
- **Example:** the example uses `cheb` from the quick start.

```js
const w = cheb.f64.minimaxWeighted(Math.exp, (t) => Math.exp(-t), 0, 1, 1, 1e-8);
console.log(w.levelledError.toFixed(6), w.status);
```

```text
0.061573 converged
```

- **Method:** The same as `minimax`.

### `minimaxWorkLen`

- **In plain words:** Gives the length of the work list that `minimax` needs. The module makes this list itself, so you rarely need the number.
- **Call:** `cheb.f64.minimaxWorkLen(degree)`. Single precision: `cheb.f32.minimaxWorkLen(degree)`.
- **Inputs:** `degree`: a whole number, 0 to 50.
- **Result:** a number: 7 times (degree + 2), plus 2.
- **Errors:** `too_large`: `degree` is above 50. Use a lower degree.
- **Example:** the example uses `cheb` from the quick start.

```js
console.log(cheb.f64.minimaxWorkLen(2));
```

```text
30
```

- **Method:** A formula.

## Errors

A failed call throws `ChebError`. It extends `Error`.
Its fields are `status` (the number), `code` (the name), `input`, `reason`, `expected` and `found`.
`STATUS` maps each name to its number.

| Status | Code | Meaning |
|---|---|---|
| 0 | `ok` | The call worked. No error is thrown. |
| 1 | `invalid_input` | An input is not valid, for example NaN or `a >= b`. |
| 2 | `too_large` | A size is above the limit. |
| 3 | `length_mismatch` | Two lists have different lengths. |
| 4 | `slice_too_short` | A list is too short. |
| 5 | `empty_slice` | A list that must have numbers is empty. |
| 6 | `no_convergence` | An iteration did not converge. |
| 7 | `null_pointer` | A required pointer is null. |
| 8 | `panic` | The core caught a Rust panic. |
| 9 | `unknown_error` | The core gave an error that has no name here. |
| 100 | `bad_call` | A wrong call, for example an unknown name or a length that is not a whole number. |

A Rust panic that is not caught is a `WebAssembly.RuntimeError`.

## Number types

Plain functions take JavaScript `number` values and use double precision under `cheb.f64`.
The same plain names under `cheb.f32` use single precision.
The added endings work under either object. They keep the input arrays of the caller unchanged.

`F32` takes numbers, rounds each real input with `Math.fround`, and uses single precision
for the calculation and result. This includes array elements and callback values.
Counts stay whole numbers. A value outside finite single precision throws `RangeError`.

```js
console.log(cheb.f64.evalSeriesF32([1, 2, 3], 0.5));
```

```text
0.5
```

`Ratio` takes a `bigint` or `{ num, den }` with bigint parts for each real input.
You can mix them, including in arrays. Counts still take numbers. Callback arguments and results keep their current number types.
All ratio forms in the current register return a rounded `number`.
An exact form, when the register defines one, returns `{ num, den }` with bigint parts.

```js
console.log(cheb.f64.evalSeriesRatio([1n, 2n, 3n], { num: 1n, den: 2n }));
```

```text
0.5
```

`I64` takes bigint integers for each real input and returns a rounded number.

```js
console.log(cheb.f64.evalSeriesI64([1n, 2n, 3n], 0n));
```

```text
-2
```

Bigint inputs and ratio parts must fit a signed 64-bit integer. Rounded forms also
reject parts outside the safe JavaScript integer range. Thus `2n ** 53n + 1n`
throws `RangeError` rather than losing a bit. A zero denominator also throws `RangeError`.
The declarations in `cheb.d.ts` name every available form and its input types.
`fromFnAdaptiveI64` cannot express a tolerance strictly between zero and one;
use `fromFnAdaptiveRatio` with a fractional tolerance instead.

All functions with a single-precision form in `docs/number-forms.tsv` have an `F32` ending.
`minimaxWorkLen` has none: it sizes work space and has no real input or output.
Only the ratio and integer forms present in that register exist here.
There are no additional omissions for arrays or structures: the current binding already
copies their values in JavaScript, and the numerical library needs no new allocation.
The following groups have no `Ratio` or `I64` ending:

- `seriesAdd`, `seriesMultiply`, `seriesMultiplyX`, `seriesFromMonomial`,
  `seriesToMonomial`, `seriesQuotient`, `seriesCompose`, `derivative`, `derivativeN`,
  `integral`, `roots`, `seriesExtrema`, and the eight `values*ToCoeffs*` /
  `coeffsToValues*` transforms: the register excludes ratio and integer output buffers.
- `fromFn`, `minimax`, `minimaxWeighted`: the register excludes callback conversion.
- `chebyshevPointsFirst`, `chebyshevPointsSecond`, `barycentricWeightsFirst`,
  `barycentricWeightsSecond`, `clenshawCurtisWeights`, `fejerWeights`,
  `hessenbergEigenvalues`, `fastWorkLen`, `minimaxWorkLen`: these take no real input.

These functions use their plain or single-precision forms.

## Accuracy

The validation report has 42 entries (21 routines, each in `f64` and `f32`) and 3047 test rows.
Each row compares a result of the Rust core with a value that mpmath calculates at 60 digits.
The report gives the largest error divided by its allowed bound. A value of at most 1 passes. The largest value is 0.6723.
This package gives the same bits as the Rust build for the same call. The tests replay the same inputs and find no difference.
These are measured results on test inputs. They are not error guarantees for all inputs.
Read the [validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json).

## Release notes

- **0.1.1 (2026-12-12):** first release on npm. A WebAssembly module with a JavaScript wrapper. Every routine of the Rust library is available. The results have the same bits as the Rust build.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

- Every number comes from the packaged `cheb.wasm` file. The JavaScript wrapper in `cheb.js` computes no number.
- The wrapper checks types and lengths before a call. A wrong call gives status 100 from the wrapper.
- A callback (`fn`) runs in JavaScript. The module calls it for each sample point.
- The gate builds the module, checks the types, and replays every test row under Node. The result bits must equal the native build for `f64` and `f32`.
- The text of this page is checked by the test `wasm/tests/readme.mjs`: it runs each `js` example block and compares its output with the `text` block after it.
- More detail: [docs/wasm.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/wasm.md).

Licence: MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
