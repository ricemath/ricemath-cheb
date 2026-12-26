/** A result with the standard uncertainty of each output (the errors of the samples are independent). */
export interface Uncertain { value: Float64Array; std: Float64Array }
export const STATUS: {
  readonly OK: 0;
  readonly INVALID_INPUT: 1;
  readonly TOO_LARGE: 2;
  readonly LENGTH_MISMATCH: 3;
  readonly SLICE_TOO_SHORT: 4;
  readonly EMPTY_SLICE: 5;
  readonly NO_CONVERGENCE: 6;
  readonly NULL_POINTER: 7;
  readonly PANIC: 8;
  readonly UNKNOWN_ERROR: 9;
  readonly BAD_CALL: 100;
};

export class ChebError extends Error {
  name: "ChebError";
  status: number;
  code: string;
  input: string;
  reason: string;
  expected: number;
  found: number;
  constructor(
    status: number,
    code: string,
    input: string,
    reason: string,
    expected: number,
    found: number,
  );
}

export interface Eigenvalues {
  re: Float64Array;
  im: Float64Array;
}

export interface Functions {
  call(name: string, args: ArrayLike<number>, fn?: (value: number) => number): Float64Array;
  chebyshevPointsFirst(n: number): Float64Array;
  chebyshevPointsSecond(n: number): Float64Array;
  valuesToCoeffs(values: ArrayLike<number>): Float64Array;
  valuesToCoeffs(values: ArrayLike<number>, stdDev: number | ArrayLike<number>): Uncertain;
  coeffsToValues(coeffs: ArrayLike<number>): Float64Array;
  coeffsToValues(coeffs: ArrayLike<number>, stdDev: number | ArrayLike<number>): Uncertain;
  valuesToCoeffsFast(values: ArrayLike<number>): Float64Array;
  valuesFirstToCoeffsFast(values: ArrayLike<number>): Float64Array;
  coeffsToValuesFast(coeffs: ArrayLike<number>): Float64Array;
  coeffsToValuesFirstFast(coeffs: ArrayLike<number>): Float64Array;
  fastWorkLen(n: number): number;
  amplitudePhase(re: number, reStd: number, im: number, imStd: number): { amp: number; ampStd: number; phase: number; phaseStd: number };
  valuesFirstToCoeffs(values: ArrayLike<number>): Float64Array;
  coeffsToValuesFirst(coeffs: ArrayLike<number>): Float64Array;
  barycentricWeightsFirst(n: number): Float64Array;
  barycentricWeightsSecond(n: number): Float64Array;
  derivative(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  integral(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  seriesMultiplyX(coeffs: ArrayLike<number>): Float64Array;
  seriesFromMonomial(a: ArrayLike<number>): Float64Array;
  seriesAdd(x: ArrayLike<number>, y: ArrayLike<number>): Float64Array;
  seriesMultiply(x: ArrayLike<number>, y: ArrayLike<number>, outLen: number): Float64Array;
  seriesToMonomial(coeffs: ArrayLike<number>): Float64Array;
  derivativeAt(a: number, b: number, coeffs: ArrayLike<number>, t: number): number;
  derivativeN(a: number, b: number, coeffs: ArrayLike<number>, m: number): Float64Array;
  integralBetween(a: number, b: number, coeffs: ArrayLike<number>, u: number, v: number): number;
  clenshawCurtisWeights(n: number): Float64Array;
  fejerWeights(n: number): Float64Array;
  barycentricDerivative(values: ArrayLike<number>, x: number): number;
  barycentricDerivativeFirst(values: ArrayLike<number>, x: number): number;
  seriesExtrema(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  seriesQuotient(a: ArrayLike<number>, b: ArrayLike<number>, n: number): Float64Array;
  seriesCompose(f: ArrayLike<number>, g: ArrayLike<number>, n: number): Float64Array;
  roots(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  fromFn(fn: (value: number) => number, a: number, b: number, n: number): Float64Array;
  fromFnAdaptive(fn: (value: number) => number, a: number, b: number, tol: number, cap?: number): Float64Array;
  minimax(fn: (value: number) => number, a: number, b: number, degree: number, tol?: number, maxIter?: number): Minimax;
  minimaxWeighted(fn: (value: number) => number, w: (value: number) => number, a: number, b: number, degree: number, tol?: number, maxIter?: number): Minimax;
  minimaxWorkLen(degree: number): number;
  evalSeries(coeffs: ArrayLike<number>, x: number): number;
  evalSeries(coeffs: ArrayLike<number>, x: number, stdDev: number | ArrayLike<number>): { value: number; std: number };
  evalSeriesOn(a: number, b: number, coeffs: ArrayLike<number>, t: number): number;
  barycentricEval(values: ArrayLike<number>, x: number): number;
  barycentricEvalFirst(values: ArrayLike<number>, x: number): number;
  definiteIntegral(a: number, b: number, coeffs: ArrayLike<number>): number;
  hessenbergEigenvalues(h: ArrayLike<number>, n: number): Eigenvalues;
}

export interface Minimax {
  coeffs: Float64Array;
  levelledError: number;
  maxError: number;
  iterations: number;
  status: "converged" | "rounding_limit";
}

export interface Cheb {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  testFunctionNames: readonly string[];
  testFunction(name: string, type: "f64" | "f32"): (value: number) => number;
  f64: Functions;
  f32: Functions;
}

/**
 * With no `source`, loads the module file `cheb.wasm` packaged next to `cheb.js`
 * (Node: read from the file system; browser: fetch).
 */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Cheb>;
