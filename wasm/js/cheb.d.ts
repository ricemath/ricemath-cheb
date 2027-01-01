// @generated number forms by tools/gen_wasm_number_forms.py.
/** A signed integer or a ratio with signed 64-bit bigint parts. */
export type RatioInput = bigint | { num: bigint; den: bigint };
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
  // @generated number forms: begin
  fromFnAdaptiveF32(fn: (value: number) => number, a: number, b: number, tol: number, cap?: number): Float64Array;
  fromFnAdaptiveRatio(fn: (value: number) => number, a: RatioInput, b: RatioInput, tol: RatioInput, cap?: number): Float64Array;
  fromFnAdaptiveI64(fn: (value: number) => number, a: bigint, b: bigint, tol: bigint, cap?: number): Float64Array;
  seriesAddF32(x: ArrayLike<number>, y: ArrayLike<number>): Float64Array;
  seriesMultiplyF32(x: ArrayLike<number>, y: ArrayLike<number>, outLen: number): Float64Array;
  seriesMultiplyXF32(coeffs: ArrayLike<number>): Float64Array;
  seriesFromMonomialF32(a: ArrayLike<number>): Float64Array;
  seriesToMonomialF32(coeffs: ArrayLike<number>): Float64Array;
  barycentricWeightsSecondF32(n: number): Float64Array;
  barycentricWeightsFirstF32(n: number): Float64Array;
  barycentricEvalF32(values: ArrayLike<number>, x: number): number;
  barycentricEvalRatio(values: ArrayLike<RatioInput>, x: RatioInput): number;
  barycentricEvalI64(values: ArrayLike<bigint>, x: bigint): number;
  barycentricEvalFirstF32(values: ArrayLike<number>, x: number): number;
  barycentricEvalFirstRatio(values: ArrayLike<RatioInput>, x: RatioInput): number;
  barycentricEvalFirstI64(values: ArrayLike<bigint>, x: bigint): number;
  barycentricDerivativeF32(values: ArrayLike<number>, x: number): number;
  barycentricDerivativeRatio(values: ArrayLike<RatioInput>, x: RatioInput): number;
  barycentricDerivativeI64(values: ArrayLike<bigint>, x: bigint): number;
  barycentricDerivativeFirstF32(values: ArrayLike<number>, x: number): number;
  barycentricDerivativeFirstRatio(values: ArrayLike<RatioInput>, x: RatioInput): number;
  barycentricDerivativeFirstI64(values: ArrayLike<bigint>, x: bigint): number;
  derivativeF32(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  integralF32(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  definiteIntegralF32(a: number, b: number, coeffs: ArrayLike<number>): number;
  definiteIntegralRatio(a: RatioInput, b: RatioInput, coeffs: ArrayLike<RatioInput>): number;
  definiteIntegralI64(a: bigint, b: bigint, coeffs: ArrayLike<bigint>): number;
  derivativeAtF32(a: number, b: number, coeffs: ArrayLike<number>, t: number): number;
  derivativeAtRatio(a: RatioInput, b: RatioInput, coeffs: ArrayLike<RatioInput>, t: RatioInput): number;
  derivativeAtI64(a: bigint, b: bigint, coeffs: ArrayLike<bigint>, t: bigint): number;
  derivativeNF32(a: number, b: number, coeffs: ArrayLike<number>, m: number): Float64Array;
  integralBetweenF32(a: number, b: number, coeffs: ArrayLike<number>, u: number, v: number): number;
  integralBetweenRatio(a: RatioInput, b: RatioInput, coeffs: ArrayLike<RatioInput>, u: RatioInput, v: RatioInput): number;
  integralBetweenI64(a: bigint, b: bigint, coeffs: ArrayLike<bigint>, u: bigint, v: bigint): number;
  clenshawCurtisWeightsF32(n: number): Float64Array;
  fejerWeightsF32(n: number): Float64Array;
  evalSeriesF32(coeffs: ArrayLike<number>, x: number): number;
  evalSeriesF32(coeffs: ArrayLike<number>, x: number, stdDev: number | ArrayLike<number>): { value: number; std: number };
  evalSeriesRatio(coeffs: ArrayLike<RatioInput>, x: RatioInput): number;
  evalSeriesI64(coeffs: ArrayLike<bigint>, x: bigint): number;
  evalSeriesOnF32(a: number, b: number, coeffs: ArrayLike<number>, t: number): number;
  evalSeriesOnRatio(a: RatioInput, b: RatioInput, coeffs: ArrayLike<RatioInput>, t: RatioInput): number;
  evalSeriesOnI64(a: bigint, b: bigint, coeffs: ArrayLike<bigint>, t: bigint): number;
  fromFnF32(fn: (value: number) => number, a: number, b: number, n: number): Float64Array;
  seriesQuotientF32(a: ArrayLike<number>, b: ArrayLike<number>, n: number): Float64Array;
  seriesComposeF32(f: ArrayLike<number>, g: ArrayLike<number>, n: number): Float64Array;
  hessenbergEigenvaluesF32(h: ArrayLike<number>, n: number): Eigenvalues;
  chebyshevPointsFirstF32(n: number): Float64Array;
  chebyshevPointsSecondF32(n: number): Float64Array;
  minimaxF32(fn: (value: number) => number, a: number, b: number, degree: number, tol?: number, maxIter?: number): Minimax;
  minimaxWeightedF32(fn: (value: number) => number, w: (value: number) => number, a: number, b: number, degree: number, tol?: number, maxIter?: number): Minimax;
  rootsF32(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  seriesExtremaF32(a: number, b: number, coeffs: ArrayLike<number>): Float64Array;
  valuesToCoeffsF32(values: ArrayLike<number>): Float64Array;
  valuesToCoeffsF32(values: ArrayLike<number>, stdDev: number | ArrayLike<number>): Uncertain;
  coeffsToValuesF32(coeffs: ArrayLike<number>): Float64Array;
  coeffsToValuesF32(coeffs: ArrayLike<number>, stdDev: number | ArrayLike<number>): Uncertain;
  valuesFirstToCoeffsF32(values: ArrayLike<number>): Float64Array;
  coeffsToValuesFirstF32(coeffs: ArrayLike<number>): Float64Array;
  fastWorkLenF32(n: number): number;
  valuesToCoeffsFastF32(values: ArrayLike<number>): Float64Array;
  valuesFirstToCoeffsFastF32(values: ArrayLike<number>): Float64Array;
  coeffsToValuesFastF32(coeffs: ArrayLike<number>): Float64Array;
  coeffsToValuesFirstFastF32(coeffs: ArrayLike<number>): Float64Array;
  amplitudePhaseF32(re: number, reStd: number, im: number, imStd: number): { amp: number; ampStd: number; phase: number; phaseStd: number };
  amplitudePhaseRatio(re: RatioInput, reStd: RatioInput, im: RatioInput, imStd: RatioInput): { amp: number; ampStd: number; phase: number; phaseStd: number };
  amplitudePhaseI64(re: bigint, reStd: bigint, im: bigint, imStd: bigint): { amp: number; ampStd: number; phase: number; phaseStd: number };
  // @generated number forms: end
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
