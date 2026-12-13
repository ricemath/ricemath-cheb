# @ricemath/cheb, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

This package is the JavaScript and TypeScript form of `ricemath-cheb`. It has type declarations in `cheb.d.ts`. Every number comes from the packaged `cheb.wasm` file (a WebAssembly module). The JavaScript code computes no number.

Words to know:

- **Interval:** the range of inputs, from a left end `a` to a right end `b`. The unit interval runs from -1 to 1.
- **Chebyshev points:** special places on the interval where you read the function. They are close together near the ends and far apart in the middle. This spacing keeps errors small.
- **Points of the first kind:** n Chebyshev points that do not include the two ends.
- **Points of the second kind:** n Chebyshev points that include both ends.
- **Chebyshev series:** a sum of simple wave-shaped terms, written as a list of numbers.
- **Coefficient:** one number in the list of a series. The first coefficient is the term of order 0.
- **Value:** the reading of the function at one Chebyshev point.
- **Clenshaw method:** a short loop that reads a series at one point. It uses only adds and multiplies.
- **Barycentric interpolation:** a way to read the curve between points directly from the values, with no series.
- **Weights:** fixed numbers that barycentric interpolation and area rules multiply with the values.
- **Derivative:** the slope of the curve at a point.
- **Integral:** the area under the curve.
- **Root:** a place where the curve equals zero.
- **Tolerance:** the error that you accept.
- **Work slice:** a spare list that you give to a function for its own use. The function does not return it.
- **Eigenvalue:** a number that describes a square table of numbers. Roots of a series are eigenvalues of a table that the library builds.
- **Hessenberg matrix:** a square table of numbers with zeros below the first diagonal under the main one.

## Install

```sh
npm install @ricemath/cheb
```

- Version: 0.1.1 is on npm (released 2026-12-12).
- Node 22 or later. The package is an ES module only. It has no `require` entry.
- Browsers: any browser that runs WebAssembly and ES modules.
- Import line: `import { load } from "@ricemath/cheb";`

Use one instance for one thread.

### In Node

With no argument, `load()` reads `cheb.wasm` from the package folder.

```js
import { load } from "@ricemath/cheb";

const cheb = await load();
console.log(cheb.f64.evalSeries([1, 2, 3], 1));
```

### In a browser

With no argument, `load()` finds `cheb.wasm` next to `cheb.js`. Serve both files from the same folder.
A bundler can move the `.wasm` file. Then you give `load()` the file yourself.
Pass the bytes as an `ArrayBuffer` or a typed array. You can also pass a `WebAssembly.Module`.

```js
import { load } from "@ricemath/cheb";

const bytes = await (await fetch("/assets/cheb.wasm")).arrayBuffer();
const cheb = await load(bytes);
```

## Quick start

A program that gets a result. Each example on this page runs after the two lines `import { load } from "@ricemath/cheb";` and `const cheb = await load();`.

```js
console.log(cheb.version);
console.log(cheb.f64.evalSeries([1, 2, 3], 1));
console.log(Array.from(cheb.f64.chebyshevPointsSecond(3)));
```

Output:

```text
0.1.1
6
[ -1, 0, 1 ]
```

A program that shows an error. A failed call throws `ChebError`.

```js
try {
  cheb.f64.evalSeries([], 0);
} catch (err) {
  console.log(err.name, err.code, err.status, err.input);
}
```

Output:

```text
ChebError empty_slice 5 coeffs
```

## Functions

`load()` returns an object `cheb` with two sets of the same functions: `cheb.f64` (double precision) and `cheb.f32` (single precision). The sections below show `cheb.f64`. Each call has the same form on `cheb.f32`. It rounds each input to `f32` and gives `f32` values stored as numbers. The object also has `version`, `exports`, `functionNames`, `testFunctionNames` and `testFunction`.

The functions of this page:

- [`chebyshevPointsFirst`](#chebyshevpointsfirst): Gives you the places where you should read a function, when you want n points that stay inside the interval.
- [`chebyshevPointsSecond`](#chebyshevpointssecond): Gives you the places where you should read a function, when you want n points that include both ends of the interval.
- [`valuesToCoeffs`](#valuestocoeffs): Turns n readings of a function into the n numbers of its series.
- [`coeffsToValues`](#coeffstovalues): Turns the numbers of a series back into readings at the second-kind points.
- [`valuesFirstToCoeffs`](#valuesfirsttocoeffs): Turns n readings of a function into the n numbers of its series.
- [`coeffsToValuesFirst`](#coeffstovaluesfirst): Turns the numbers of a series back into readings at the first-kind points.
- [`evalSeries`](#evalseries): Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- [`evalSeriesOn`](#evalserieson): Tells you the value of a series at one point of your own interval.
- [`barycentricWeightsSecond`](#barycentricweightssecond): Gives you the fixed weights for n second-kind points.
- [`barycentricWeightsFirst`](#barycentricweightsfirst): Gives you the fixed weights for n first-kind points.
- [`barycentricEval`](#barycentriceval): Tells you the value of a curve between its samples, with no series.
- [`barycentricEvalFirst`](#barycentricevalfirst): Tells you the value of a curve between its samples, with no series.
- [`fromFn`](#fromfn): Builds a series from a function that you can call.
- [`fromFnAdaptive`](#fromfnadaptive): Builds a series from a function, and picks the number of terms for you.
- [`derivative`](#derivative): Gives you the series of the slope of a curve.
- [`integral`](#integral): Gives you the series of the area under a curve, counted from the left end.
- [`definiteIntegral`](#definiteintegral): Tells you the total area under a curve from its left end to its right end.
- [`seriesAdd`](#seriesadd): Adds two series.
- [`seriesMultiply`](#seriesmultiply): Multiplies two series.
- [`roots`](#roots): Finds the places where a curve equals zero.
- [`hessenbergEigenvalues`](#hessenbergeigenvalues): Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal.

### `chebyshevPointsFirst`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `cheb.f64.chebyshevPointsFirst(n: number): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array`, length n. The points from -1 up to 1, without the ends. No unit.
- **Errors:** The call throws `ChebError`. `out` has length 0, or length above 4097. A count of 0 gives `empty_slice`. A count above 4097 gives `too_large`. A count that is not a whole number gives `bad_call`.
- **Example:**

```js
console.log(Array.from(cheb.f64.chebyshevPointsFirst(3)));
```

Output:

```text
[ -0.8660254037844386, 0, 0.8660254037844386 ]
```

- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshevPointsSecond`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `cheb.f64.chebyshevPointsSecond(n: number): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array`, length n. The points from -1 up to 1, with the ends. No unit.
- **Errors:** The call throws `ChebError`. `out` has length 0, or length above 4097. A count of 0 gives `empty_slice`. A count above 4097 gives `too_large`. A count that is not a whole number gives `bad_call`.
- **Example:**

```js
console.log(Array.from(cheb.f64.chebyshevPointsSecond(3)));
```

Output:

```text
[ -1, 0, 1 ]
```

- **Method:** It uses the cosine formula for the second-kind points.

### `valuesToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `cheb.f64.valuesToCoeffs(values: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `ArrayLike<number>` | units of the curve | readings at the second-kind points, in rising order | 1 to 4097 numbers, all finite |

- **Result:** `Float64Array`, same length as `values`. The coefficients of the series.
- **Errors:** The call throws `ChebError`. `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.valuesToCoeffs([1, 2, 3])));
```

Output:

```text
[ 2, 0.9999999999999999, 0 ]
```

- **Method:** It applies a cosine transform to the values.

### `coeffsToValues`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `cheb.f64.coeffsToValues(coeffs: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `ArrayLike<number>` | units of the curve | the series, lowest term first | 1 to 4097 numbers, all finite |

- **Result:** `Float64Array`, same length as `coeffs`. The values at the second-kind points, in units of the curve.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.coeffsToValues([1, 2, 3])));
```

Output:

```text
[ 2, -2, 6 ]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `valuesFirstToCoeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `cheb.f64.valuesFirstToCoeffs(values: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `ArrayLike<number>` | units of the curve | readings at the first-kind points, in rising order | 1 to 4097 numbers, all finite |

- **Result:** `Float64Array`, same length as `values`. The coefficients of the series.
- **Errors:** The call throws `ChebError`. `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.valuesFirstToCoeffs([1, 2, 3])));
```

Output:

```text
[ 2, 1.1547005383792515, 2.9605947323337506e-16 ]
```

- **Method:** It applies a cosine transform for the first-kind points.

### `coeffsToValuesFirst`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `cheb.f64.coeffsToValuesFirst(coeffs: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `ArrayLike<number>` | units of the curve | the series, lowest term first | 1 to 4097 numbers, all finite |

- **Result:** `Float64Array`, same length as `coeffs`. The values at the first-kind points, in units of the curve.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.coeffsToValuesFirst([1, 2, 3])));
```

Output:

```text
[ 0.7679491924311228, -2, 4.232050807568877 ]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `evalSeries`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `cheb.f64.evalSeries(coeffs: ArrayLike<number>, x: number): number`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `ArrayLike<number>` | units of the curve | the series, lowest term first | 1 to 4097 numbers, all finite |
| `x` | `number` | none (unit interval) | the point to read | finite; accurate for -1 to 1 |

- **Result:** `number`, in units of the curve. The value of the series at `x`.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(cheb.f64.evalSeries([1, 2, 3], 1));
console.log(cheb.f32.evalSeries([1, 2, 3], 1));
```

Output:

```text
6
6
```

- **Method:** It uses the Clenshaw method.

### `evalSeriesOn`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `cheb.f64.evalSeriesOn(a: number, b: number, coeffs: ArrayLike<number>, t: number): number`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | units of x | left end of the interval | finite, less than `b` |
| `b` | `number` | units of x | right end of the interval | finite, greater than `a` |
| `coeffs` | `ArrayLike<number>` | units of the curve | the series, lowest term first | 1 to 4097 numbers, all finite |
| `t` | `number` | units of the interval | the point to read | finite; accurate from `a` to `b` |

- **Result:** `number`, in units of the curve. The value of the series at `t`.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(cheb.f64.evalSeriesOn(0, 2, [1, 2, 3], 1.5));
```

Output:

```text
0.5
```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `barycentricWeightsSecond`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `cheb.f64.barycentricWeightsSecond(n: number): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array`, length n. One weight for each second-kind point. No unit.
- **Errors:** The call throws `ChebError`. `out` has length 0, or length above 4097. A count of 0 gives `empty_slice`. A count above 4097 gives `too_large`. A count that is not a whole number gives `bad_call`.
- **Example:**

```js
console.log(Array.from(cheb.f64.barycentricWeightsSecond(3)));
```

Output:

```text
[ 0.5, -1, 0.5 ]
```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `barycentricWeightsFirst`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `cheb.f64.barycentricWeightsFirst(n: number): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | count | how many points | whole number, 1 to 4097 |

- **Result:** `Float64Array`, length n. One weight for each first-kind point. No unit.
- **Errors:** The call throws `ChebError`. `out` has length 0, or length above 4097. A count of 0 gives `empty_slice`. A count above 4097 gives `too_large`. A count that is not a whole number gives `bad_call`.
- **Example:**

```js
console.log(Array.from(cheb.f64.barycentricWeightsFirst(3)));
```

Output:

```text
[ 0.49999999999999994, -1, 0.49999999999999994 ]
```

- **Method:** It uses the closed formula for the first-kind weights.

### `barycentricEval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `cheb.f64.barycentricEval(values: ArrayLike<number>, x: number): number`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `ArrayLike<number>` | units of the curve | readings at the second-kind points, in rising order | 1 to 4097 numbers, all finite |
| `x` | `number` | none (unit interval) | the point to read | finite; accurate for -1 to 1 |

- **Result:** `number`, in units of the curve. The value at `x`.
- **Errors:** The call throws `ChebError`. `values` is empty or longer than 4097, a value is not finite, or `x` is not finite. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(cheb.f64.barycentricEval([1, 2, 3], 0.5));
```

Output:

```text
2.4999999999999996
```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentricEvalFirst`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `cheb.f64.barycentricEvalFirst(values: ArrayLike<number>, x: number): number`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `ArrayLike<number>` | units of the curve | readings at the first-kind points, in rising order | 1 to 4097 numbers, all finite |
| `x` | `number` | none (unit interval) | the point to read | finite; accurate for -1 to 1 |

- **Result:** `number`, in units of the curve. The value at `x`.
- **Errors:** The call throws `ChebError`. `values` is empty or longer than 4097, a value is not finite, or `x` is not finite. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(cheb.f64.barycentricEvalFirst([1, 2, 3], 0.5));
```

Output:

```text
2.5773502691896257
```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `fromFn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `cheb.f64.fromFn(fn: (value: number) => number, a: number, b: number, n: number): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fn` | `(value: number) => number` | input: units of x; output: units of the curve | your function | returns a finite number at each point of the interval |
| `a` | `number` | units of x | left end of the interval | finite, less than `b` |
| `b` | `number` | units of x | right end of the interval | finite, greater than `a` |
| `n` | `number` | count | how many coefficients | whole number, 1 to 4097 |

- **Result:** `Float64Array`, length n. The coefficients of the series.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite. A function result that is not finite gives `invalid_input`.
- **Example:**

```js
const coeffs = cheb.f64.fromFn(Math.exp, -1, 1, 16);
console.log(coeffs.length, coeffs[0]);
```

Output:

```text
16 1.2660658777520084
```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `fromFnAdaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `cheb.f64.fromFnAdaptive(fn: (value: number) => number, a: number, b: number, tol: number, cap?: number): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `fn` | `(value: number) => number` | input: units of x; output: units of the curve | your function | returns a finite number at each point of the interval |
| `a` | `number` | units of x | left end of the interval | finite, less than `b` |
| `b` | `number` | units of x | right end of the interval | finite, greater than `a` |
| `tol` | `number` | units of the curve | the error that you accept | above 0 and below 1 |
| `cap` | `number` (optional) | count | the most coefficients to try | whole number, at most 4097 (the default is the largest size) |

- **Result:** `Float64Array`. The coefficients that it kept. Its length is the number of terms.
- **Errors:** The call throws `ChebError`. `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance. A function result that is not finite gives `invalid_input`. If the series does not reach `tol`, the code is `no_convergence`.
- **Example:**

```js
const coeffs = cheb.f64.fromFnAdaptive(Math.exp, 0, 1, 1e-14);
console.log(coeffs.length);
```

Output:

```text
11
```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `cheb.f64.derivative(a: number, b: number, coeffs: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | units of x | left end of the interval | finite, less than `b` |
| `b` | `number` | units of x | right end of the interval | finite, greater than `a` |
| `coeffs` | `ArrayLike<number>` | units of the curve | the series, lowest term first | 1 to 4097 numbers, all finite |

- **Result:** `Float64Array`, same length as `coeffs`. The slope series, in units of the curve per unit of x. The last number is zero.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.derivative(-1, 1, [1, 2, 3])));
```

Output:

```text
[ 2, 12, 0 ]
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `cheb.f64.integral(a: number, b: number, coeffs: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | units of x | left end of the interval | finite, less than `b` |
| `b` | `number` | units of x | right end of the interval | finite, greater than `a` |
| `coeffs` | `ArrayLike<number>` | units of the curve | the series, lowest term first | 1 to 4097 numbers, all finite |

- **Result:** `Float64Array`, one longer than `coeffs`. The area series, in units of the curve times units of x. The area at `a` is zero.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.integral(-1, 1, [1, 2, 3])));
```

Output:

```text
[ -0.5, -0.5, 0.5, 0.5 ]
```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `definiteIntegral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `cheb.f64.definiteIntegral(a: number, b: number, coeffs: ArrayLike<number>): number`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | units of x | left end of the interval | finite, less than `b` |
| `b` | `number` | units of x | right end of the interval | finite, greater than `a` |
| `coeffs` | `ArrayLike<number>` | units of the curve | the series, lowest term first | 1 to 4097 numbers, all finite |

- **Result:** `number`, in units of the curve times units of x. The area from `a` to `b`.
- **Errors:** The call throws `ChebError`. `coeffs` is empty or longer than 4097, or a coefficient is not finite. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(cheb.f64.definiteIntegral(-1, 1, [1, 2, 3]));
```

Output:

```text
0
```

- **Method:** It adds the known area of each even term and scales by the half width.

### `seriesAdd`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `cheb.f64.seriesAdd(x: ArrayLike<number>, y: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | units of the curve | the first series | 1 to 4097 numbers, all finite |
| `y` | `ArrayLike<number>` | units of the curve | the second series | 1 to 4097 numbers, all finite; the length may differ from `x` |

- **Result:** `Float64Array`, as long as the longer input. The sum series.
- **Errors:** The call throws `ChebError`. `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.seriesAdd([1, 2], [3, 4, 5])));
```

Output:

```text
[ 4, 6, 5 ]
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `seriesMultiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `cheb.f64.seriesMultiply(x: ArrayLike<number>, y: ArrayLike<number>, outLen: number): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `ArrayLike<number>` | units of the curve | the first series | 1 to 4097 numbers, all finite |
| `y` | `ArrayLike<number>` | units of the curve | the second series | 1 to 4097 numbers, all finite |
| `outLen` | `number` | count | how many terms of the product to keep | whole number, 1 to 4097; terms past `outLen` are dropped |

- **Result:** `Float64Array`, length `outLen`. The product series.
- **Errors:** The call throws `ChebError`. `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097. A list that is empty gives `empty_slice`. A list that is too long gives `too_large`. A number that is not finite, or an interval with `a` not below `b`, gives `invalid_input`.
- **Example:**

```js
console.log(Array.from(cheb.f64.seriesMultiply([1, 2], [3, 4], 3)));
```

Output:

```text
[ 7, 10, 4 ]
```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `cheb.f64.roots(a: number, b: number, coeffs: ArrayLike<number>): Float64Array`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | units of x | left end of the interval | finite, less than `b` |
| `b` | `number` | units of x | right end of the interval | finite, greater than `a` |
| `coeffs` | `ArrayLike<number>` | units of the curve | the series | finite, not all zero; the degree is at most 256 |

- **Result:** `Float64Array`. The real roots in rising order, in units of x. Its length is the number found.
- **Errors:** The call throws `ChebError`. `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish. A series with all zero terms gives `invalid_input`. A degree above 256 gives `too_large`.
- **Example:**

```js
console.log(Array.from(cheb.f64.roots(-1, 1, [-0.5, 0, 1])));
```

Output:

```text
[ -0.8660254037844387, 0.8660254037844386 ]
```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `hessenbergEigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `cheb.f64.hessenbergEigenvalues(h: ArrayLike<number>, n: number): Eigenvalues`. The same call exists on `cheb.f32`. It rounds each input to single precision (`f32`) and gives `f32` values, stored in JavaScript numbers.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `ArrayLike<number>` | none | the n by n table, row by row | n times n numbers; the numbers on and above the first lower diagonal are finite |
| `n` | `number` | count | the size of the table | whole number, 1 to 256 |

- **Result:** `Eigenvalues`, an object with two `Float64Array` fields: `re` (real parts) and `im` (imaginary parts), each of length n.
- **Errors:** The call throws `ChebError`. `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps. A list of the wrong length gives `length_mismatch`. A value that is not finite gives `invalid_input`.
- **Example:**

```js
const e = cheb.f64.hessenbergEigenvalues([2, 0, 0, 3], 2);
console.log(Array.from(e.re), Array.from(e.im));
```

Output:

```text
[ 2, 3 ] [ 0, 0 ]
```

- **Method:** It uses the shifted QR method. ---


### More functions

These functions are in `cheb.f64` and `cheb.f32` too. Their sections are not written yet.

| Function | Call | Use |
|---|---|---|
| `seriesMultiplyX` | `cheb.f64.seriesMultiplyX(coeffs)` | Multiplies a series by x. The result has one more term. |
| `seriesFromMonomial` | `cheb.f64.seriesFromMonomial(a)` | Turns the coefficients of a plain power series (1, x, x squared, ...) into a Chebyshev series. |
| `seriesToMonomial` | `cheb.f64.seriesToMonomial(coeffs)` | Turns a Chebyshev series into the coefficients of a plain power series. |
| `derivativeAt` | `cheb.f64.derivativeAt(a, b, coeffs, t)` | Gives the slope of a series at one point `t`. |
| `derivativeN` | `cheb.f64.derivativeN(a, b, coeffs, m)` | Gives the series of the m-th slope. |
| `integralBetween` | `cheb.f64.integralBetween(a, b, coeffs, u, v)` | Gives the area of a series between `u` and `v`. |
| `clenshawCurtisWeights` | `cheb.f64.clenshawCurtisWeights(n)` | Gives n weights that add up samples to an area (Clenshaw-Curtis rule). |
| `fejerWeights` | `cheb.f64.fejerWeights(n)` | Gives n weights that add up samples to an area (Fejer rule). |
| `barycentricDerivative` | `cheb.f64.barycentricDerivative(values, x)` | Gives the slope at `x` from readings at the second-kind points. The slope is in unit coordinates. |
| `barycentricDerivativeFirst` | `cheb.f64.barycentricDerivativeFirst(values, x)` | The same, for readings at the first-kind points. |
| `seriesExtrema` | `cheb.f64.seriesExtrema(a, b, coeffs)` | Gives four numbers: place of the lowest value, the lowest value, place of the highest value, the highest value. |
| `seriesQuotient` | `cheb.f64.seriesQuotient(a, b, n)` | Divides one series by another and gives n coefficients. The divisor must not be zero at the sample points. |
| `seriesCompose` | `cheb.f64.seriesCompose(f, g, n)` | Puts series g inside series f and gives n coefficients. g must stay within -1 to 1. |

## Errors

A failed call throws `ChebError`. It extends `Error`. Its fields are:

- `status`: the number of the code.
- `code`: the name of the code.
- `input`: the name of the input that caused the error. It can be empty.
- `reason`: a short text.
- `expected` and `found`: a limit and the size that you gave, when the code is about a size. Else 0.

`STATUS` maps each code name to its number. Use `err instanceof ChebError` to test a thrown value.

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

Status 100 means a wrong call, for example a length that is not a whole number. A Rust panic is a `WebAssembly.RuntimeError`, not a `ChebError`.

## Number types

- Every argument and every result is a JavaScript number (`f64`).
- Lists are `Float64Array` or array-like lists of numbers. Lists that come back are `Float64Array`.
- The `f32` functions round each float argument to `f32`. They return `f32` values stored as `f64`.
- Counts and lengths must be whole numbers from 0 to 16777216. Each function has a smaller limit of its own.
- The intervals `[a, b]` use the units of your own variable. The functions add no unit.
- TypeScript: `cheb.d.ts` gives the type of each function. `Eigenvalues` has `re` and `im`.

## Accuracy

The tests compared each result of 3047 test rows with a value that was calculated at 60 digits. This covers 21 routines, each in `f64` and `f32`. The largest error is 0.6723 of the error that the test allows, so every row passes. This is a measured result. It is not a guarantee for all inputs. Each result has the same bits as the Rust result of the same call.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-12)

- First release on npm.
- A WebAssembly module with a JavaScript wrapper. Every routine of the Rust crate is available.
- The results have the same bits as the Rust build.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Technical notes

- The wrapper in `cheb.js` has no formula. It copies lists into the module memory, calls the module, and turns a status code into a `ChebError`.
- The module is the Rust crate `ricemath-cheb-wasm`. Details of the build are in [docs/wasm.md](https://github.com/ricemath/ricemath-cheb/blob/main/docs/wasm.md).
- Names of the module routines are in `cheb.functionNames`. `call(name, args, fn?)` calls one by name.
- The gate builds the module, checks the types, replays the test rows under Node and compares the bits with the native build. The test `wasm/tests/readme.mjs` runs each example of this page and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
