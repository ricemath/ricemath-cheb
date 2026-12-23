import { ChebError, STATUS } from "../../wasm/js/cheb.js";
import { call, engine } from "./engine.ts";

function length(out: number, expected?: number, max = 4097): number {
  if (!Number.isInteger(out) || out < 1 || out > max) {
    throw new ChebError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "out",
      `integer in 1..${String(max)}`,
      0,
      0,
    );
  }
  if (expected !== undefined && out !== expected) {
    throw new ChebError(STATUS.LENGTH_MISMATCH, "length_mismatch", "out", "length", expected, out);
  }
  return out;
}
function uncertainColumn(result: { value: Float64Array; std: Float64Array }): number[][] {
  return Array.from(result.value, (value: number, i: number): number[] => [
    value,
    result.std[i] ?? NaN,
  ]);
}
function column(values: Float64Array): number[][] {
  return Array.from(values, (value: number): number[] => [value]);
}
/**
 * Adds two series on the same interval.
 * @customfunction SERIES_ADD
 * @param a Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param b Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param out Coefficient count; integer equal to the larger input count.
 * @returns Chebyshev coefficients as a column, in the input units.
 */
export function series_add(a: number[][], b: number[][], out: number): number[][] {
  return call(() => {
    const left = a.flat(),
      right = b.flat();
    length(out, Math.max(left.length, right.length));
    return column(engine().f64.seriesAdd(left, right));
  });
}
/**
 * Multiplies two series on the same interval and truncates to out coefficients.
 * @customfunction SERIES_MULTIPLY
 * @param a Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param b Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param out Coefficient count; integer in 1 to 4097.
 * @returns Chebyshev coefficients as a column, in the product of the input units.
 */
export function series_multiply(a: number[][], b: number[][], out: number): number[][] {
  return call(() => column(engine().f64.seriesMultiply(a.flat(), b.flat(), length(out))));
}
/**
 * Multiplies a series by the unit coordinate x = to_unit(t).
 * @customfunction SERIES_MULTIPLY_X
 * @param coeffs Chebyshev coefficients; 1 to 4097 finite values.
 * @param out Coefficient count; integer equal to the input count plus 1, at most 4098.
 * @returns Chebyshev coefficients as a column, in the input units, with no interval scale.
 */
export function series_multiply_x(coeffs: number[][], out: number): number[][] {
  return call(() => {
    const values = coeffs.flat();
    length(out, values.length + 1, 4098);
    return column(engine().f64.seriesMultiplyX(values));
  });
}
/**
 * Converts ascending powers of x = to_unit(t) to Chebyshev coefficients.
 * @customfunction SERIES_FROM_MONOMIAL
 * @param a Power coefficients; 1 to 4097 finite values. Large lengths can lose precision.
 * @param out Coefficient count; integer equal to the input count.
 * @returns Chebyshev coefficients as a column, in the input units.
 */
export function series_from_monomial(a: number[][], out: number): number[][] {
  return call(() => {
    const values = a.flat();
    length(out, values.length);
    return column(engine().f64.seriesFromMonomial(values));
  });
}

function integer(value: number, max = 16777216): number {
  if (!Number.isInteger(value) || value < 0 || value > max) {
    throw new ChebError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "count",
      "whole number in range",
      0,
      0,
    );
  }
  return value;
}
function endpoints(interval: number[][]): [number, number] {
  const values = interval.flat();
  if (values.length !== 2)
    throw new ChebError(
      STATUS.LENGTH_MISMATCH,
      "length_mismatch",
      "interval",
      "two endpoints",
      2,
      values.length,
    );
  return [values[0] ?? NaN, values[1] ?? NaN];
}
/**
 * Converts a series to ascending powers of the unit coordinate.
 * @customfunction SERIES_TO_MONOMIAL
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param out Output count; integer equal to the input count, 1 to 4097.
 * @returns Power coefficients as a column, in input units.
 */
export function series_to_monomial(coeffs: number[][], out: number): number[][] {
  return call(() => {
    const v = coeffs.flat();
    length(out, v.length);
    return column(engine().f64.seriesToMonomial(v));
  });
}
/**
 * Forms the first derivative series.
 * @customfunction DERIVATIVE
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param out Output count; integer equal to input count.
 * @returns Coefficients as a column, in p/t units.
 */
export function derivative(interval: number[][], coeffs: number[][], out: number): number[][] {
  return call(() => {
    const v = coeffs.flat();
    length(out, v.length);
    return column(engine().f64.derivative(...endpoints(interval), v));
  });
}
/**
 * Forms the integral series, zero at the left endpoint.
 * @customfunction INTEGRAL
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param out Output count; integer equal to input count plus 1, at most 4098.
 * @returns Coefficients as a column, in p*t units.
 */
export function integral(interval: number[][], coeffs: number[][], out: number): number[][] {
  return call(() => {
    const v = coeffs.flat();
    length(out, v.length + 1, 4098);
    return column(engine().f64.integral(...endpoints(interval), v));
  });
}
/**
 * Integrates over the full interval.
 * @customfunction DEFINITE_INTEGRAL
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @returns Scalar integral in p*t units.
 */
export function definite_integral(interval: number[][], coeffs: number[][]): number {
  return call(() => engine().f64.definiteIntegral(...endpoints(interval), coeffs.flat()));
}
/**
 * Evaluates the derivative at a coordinate.
 * @customfunction DERIVATIVE_AT
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param t Finite coordinate in interval units; outside accuracy is not promised.
 * @returns Scalar derivative in p/t units.
 */
export function derivative_at(interval: number[][], coeffs: number[][], t: number): number {
  return call(() => engine().f64.derivativeAt(...endpoints(interval), coeffs.flat(), t));
}
/**
 * Integrates between two coordinates.
 * @customfunction INTEGRAL_BETWEEN
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param u Finite start in interval units.
 * @param v Finite end in interval units; reversed limits change sign.
 * @returns Scalar integral in p*t units.
 */
export function integral_between(
  interval: number[][],
  coeffs: number[][],
  u: number,
  v: number,
): number {
  return call(() => engine().f64.integralBetween(...endpoints(interval), coeffs.flat(), u, v));
}
/**
 * Evaluates a series on its interval.
 * @customfunction EVAL_SERIES_ON
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param t Finite coordinate in interval units; outside accuracy is not promised.
 * @returns Scalar value in input units.
 */
export function eval_series_on(interval: number[][], coeffs: number[][], t: number): number {
  return call(() => engine().f64.evalSeriesOn(...endpoints(interval), coeffs.flat(), t));
}
/**
 * Finds real roots on the interval; trimmed degree at most 256.
 * @customfunction ROOTS
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @returns Roots as a column in coordinate units.
 */
export function roots(interval: number[][], coeffs: number[][]): number[][] {
  return call(() => column(engine().f64.roots(...endpoints(interval), coeffs.flat())));
}
/**
 * Finds extrema on the closed interval; trimmed degree at most 256.
 * @customfunction SERIES_EXTREMA
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @returns One row [t_min, min, t_max, max], coordinate and input units.
 */
export function series_extrema(interval: number[][], coeffs: number[][]): number[][] {
  return call(() => [
    Array.from(engine().f64.seriesExtrema(...endpoints(interval), coeffs.flat())),
  ]);
}
/**
 * Forms the derivative of order m.
 * @customfunction DERIVATIVE_N
 * @param interval Endpoints [a, b] in coordinate units; finite a < b.
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param m Order; integer in 0 to 16777216; order zero copies.
 * @param out Output count; integer equal to the input count, 1 to 4097.
 * @returns Coefficients as a column in p/t^m units.
 */
export function derivative_n(
  interval: number[][],
  coeffs: number[][],
  m: number,
  out: number,
): number[][] {
  return call(() => {
    const v = coeffs.flat();
    integer(m);
    length(out, v.length);
    return column(engine().f64.derivativeN(...endpoints(interval), v, m));
  });
}
/**
 * Makes second-kind quadrature weights on [-1, 1].
 * @customfunction CLENSHAW_CURTIS_WEIGHTS
 * @param out Point count; integer in 1 to 4097.
 * @returns Dimensionless values as a column.
 */
export function clenshaw_curtis_weights(out: number): number[][] {
  return call(() => column(engine().f64.clenshawCurtisWeights(integer(out))));
}
/**
 * Makes first-kind quadrature weights on [-1, 1].
 * @customfunction FEJER_WEIGHTS
 * @param out Point count; integer in 1 to 4097.
 * @returns Dimensionless values as a column.
 */
export function fejer_weights(out: number): number[][] {
  return call(() => column(engine().f64.fejerWeights(integer(out))));
}
/**
 * Makes rising first-kind points on [-1, 1].
 * @customfunction CHEBYSHEV_POINTS_FIRST
 * @param out Point count; integer in 1 to 4097.
 * @returns Dimensionless values as a column.
 */
export function chebyshev_points_first(out: number): number[][] {
  return call(() => column(engine().f64.chebyshevPointsFirst(integer(out))));
}
/**
 * Makes rising second-kind points on [-1, 1].
 * @customfunction CHEBYSHEV_POINTS_SECOND
 * @param out Point count; integer in 1 to 4097.
 * @returns Dimensionless values as a column.
 */
export function chebyshev_points_second(out: number): number[][] {
  return call(() => column(engine().f64.chebyshevPointsSecond(integer(out))));
}
/**
 * Makes weights for rising first-kind points.
 * @customfunction BARYCENTRIC_WEIGHTS_FIRST
 * @param out Point count; integer in 1 to 4097.
 * @returns Dimensionless values as a column.
 */
export function barycentric_weights_first(out: number): number[][] {
  return call(() => column(engine().f64.barycentricWeightsFirst(integer(out))));
}
/**
 * Makes weights for rising second-kind points.
 * @customfunction BARYCENTRIC_WEIGHTS_SECOND
 * @param out Point count; integer in 1 to 4097.
 * @returns Dimensionless values as a column.
 */
export function barycentric_weights_second(out: number): number[][] {
  return call(() => column(engine().f64.barycentricWeightsSecond(integer(out))));
}
/**
 * Evaluates the interpolating polynomial.
 * @customfunction EVAL_SERIES
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param x Finite dimensionless coordinate; accuracy holds on [-1, 1].
 * @param std_dev Optional coefficient standard uncertainties: one cell or one per coefficient; finite, not negative. Independent errors.
 * @returns Scalar value, or one row [value, standard uncertainty], in input units.
 */
export function eval_series(
  coeffs: number[][],
  x: number,
  std_dev?: number[][],
): number | number[][] {
  return call(() => {
    if (std_dev === undefined) return engine().f64.evalSeries(coeffs.flat(), x);
    const result = engine().f64.evalSeries(coeffs.flat(), x, std_dev.flat());
    return [[result.value, result.std]];
  });
}
/**
 * Evaluates the interpolating polynomial.
 * @customfunction BARYCENTRIC_EVAL
 * @param values Samples at rising second-kind points; 1 to 4097 finite values.
 * @param x Finite dimensionless coordinate; accuracy holds on [-1, 1].
 * @returns Scalar value in input units.
 */
export function barycentric_eval(values: number[][], x: number): number {
  return call(() => engine().f64.barycentricEval(values.flat(), x));
}
/**
 * Evaluates the interpolating polynomial.
 * @customfunction BARYCENTRIC_EVAL_FIRST
 * @param values Samples at rising first-kind points; 1 to 4097 finite values.
 * @param x Finite dimensionless coordinate; accuracy holds on [-1, 1].
 * @returns Scalar value in input units.
 */
export function barycentric_eval_first(values: number[][], x: number): number {
  return call(() => engine().f64.barycentricEvalFirst(values.flat(), x));
}
/**
 * Evaluates the derivative of the interpolating polynomial.
 * @customfunction BARYCENTRIC_DERIVATIVE
 * @param values Samples at rising second-kind points; 1 to 4097 finite values.
 * @param x Finite dimensionless coordinate; accuracy holds on [-1, 1].
 * @returns Scalar value in input units.
 */
export function barycentric_derivative(values: number[][], x: number): number {
  return call(() => engine().f64.barycentricDerivative(values.flat(), x));
}
/**
 * Evaluates the derivative of the interpolating polynomial.
 * @customfunction BARYCENTRIC_DERIVATIVE_FIRST
 * @param values Samples at rising first-kind points; 1 to 4097 finite values.
 * @param x Finite dimensionless coordinate; accuracy holds on [-1, 1].
 * @returns Scalar value in input units.
 */
export function barycentric_derivative_first(values: number[][], x: number): number {
  return call(() => engine().f64.barycentricDerivativeFirst(values.flat(), x));
}
/**
 * Transforms second-kind samples and coefficients.
 * @customfunction VALUES_TO_COEFFS
 * @param values Samples at rising second-kind points; 1 to 4097 finite values.
 * @param out Output count; integer equal to the input count, 1 to 4097.
 * @param std_dev Optional standard uncertainties: one cell or one per input; finite, not negative. Independent input errors.
 * @returns A value column, or rows [value, standard uncertainty], in input units.
 */
export function values_to_coeffs(
  values: number[][],
  out: number,
  std_dev?: number[][],
): number[][] {
  return call(() => {
    const v = values.flat();
    length(out, v.length);
    return std_dev === undefined
      ? column(engine().f64.valuesToCoeffs(v))
      : uncertainColumn(engine().f64.valuesToCoeffs(v, std_dev.flat()));
  });
}
/**
 * Transforms second-kind samples and coefficients.
 * @customfunction COEFFS_TO_VALUES
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param out Output count; integer equal to the input count, 1 to 4097.
 * @param std_dev Optional standard uncertainties: one cell or one per input; finite, not negative. Independent input errors.
 * @returns A value column, or rows [value, standard uncertainty], in input units.
 */
export function coeffs_to_values(
  coeffs: number[][],
  out: number,
  std_dev?: number[][],
): number[][] {
  return call(() => {
    const v = coeffs.flat();
    length(out, v.length);
    return std_dev === undefined
      ? column(engine().f64.coeffsToValues(v))
      : uncertainColumn(engine().f64.coeffsToValues(v, std_dev.flat()));
  });
}
/**
 * Transforms first-kind samples and coefficients.
 * @customfunction VALUES_FIRST_TO_COEFFS
 * @param values Samples at rising first-kind points; 1 to 4097 finite values.
 * @param out Output count; integer equal to the input count, 1 to 4097.
 * @returns Values as a column in input units.
 */
export function values_first_to_coeffs(values: number[][], out: number): number[][] {
  return call(() => {
    const v = values.flat();
    length(out, v.length);
    return column(engine().f64.valuesFirstToCoeffs(v));
  });
}
/**
 * Transforms first-kind samples and coefficients.
 * @customfunction COEFFS_TO_VALUES_FIRST
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 4097 finite values.
 * @param out Output count; integer equal to the input count, 1 to 4097.
 * @returns Values as a column in input units.
 */
export function coeffs_to_values_first(coeffs: number[][], out: number): number[][] {
  return call(() => {
    const v = coeffs.flat();
    length(out, v.length);
    return column(engine().f64.coeffsToValuesFirst(v));
  });
}
/**
 * Transforms second-kind samples to coefficients by the fast method.
 * @customfunction VALUES_TO_COEFFS_FAST
 * @param values Samples at rising second-kind points; 1 to 16777216 finite values.
 * @param out Output count; integer equal to the input count, 1 to 16777216.
 * @returns Values as a column in input units.
 */
export function values_to_coeffs_fast(values: number[][], out: number): number[][] {
  return call(() => {
    const v = values.flat();
    length(out, v.length, 16777216);
    return column(engine().f64.valuesToCoeffsFast(v));
  });
}
/**
 * Transforms first-kind samples to coefficients by the fast method.
 * @customfunction VALUES_FIRST_TO_COEFFS_FAST
 * @param values Samples at rising first-kind points; 1 to 16777216 finite values.
 * @param out Output count; integer equal to the input count, 1 to 16777216.
 * @returns Values as a column in input units.
 */
export function values_first_to_coeffs_fast(values: number[][], out: number): number[][] {
  return call(() => {
    const v = values.flat();
    length(out, v.length, 16777216);
    return column(engine().f64.valuesFirstToCoeffsFast(v));
  });
}
/**
 * Transforms coefficients to second-kind samples by the fast method.
 * @customfunction COEFFS_TO_VALUES_FAST
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 16777216 finite values.
 * @param out Output count; integer equal to the input count, 1 to 16777216.
 * @returns Values as a column in input units.
 */
export function coeffs_to_values_fast(coeffs: number[][], out: number): number[][] {
  return call(() => {
    const v = coeffs.flat();
    length(out, v.length, 16777216);
    return column(engine().f64.coeffsToValuesFast(v));
  });
}
/**
 * Transforms coefficients to first-kind samples by the fast method.
 * @customfunction COEFFS_TO_VALUES_FIRST_FAST
 * @param coeffs Chebyshev coefficients, c_0 first; 1 to 16777216 finite values.
 * @param out Output count; integer equal to the input count, 1 to 16777216.
 * @returns Values as a column in input units.
 */
export function coeffs_to_values_first_fast(coeffs: number[][], out: number): number[][] {
  return call(() => {
    const v = coeffs.flat();
    length(out, v.length, 16777216);
    return column(engine().f64.coeffsToValuesFirstFast(v));
  });
}
/**
 * Gives the work length that the fast transforms use for n samples.
 * @customfunction FAST_WORK_LEN
 * @param n Sample count; integer in 1 to 16777216.
 * @returns Work length as a count of numbers.
 */
export function fast_work_len(n: number): number {
  return call(() => engine().f64.fastWorkLen(length(n, undefined, 16777216)));
}
/**
 * Gives the amplitude and phase of a complex value with their standard uncertainties.
 * @customfunction AMPLITUDE_PHASE
 * @param re Real part; finite.
 * @param re_std Standard uncertainty of the real part, in the unit of re; finite, not negative.
 * @param im Imaginary part, in the unit of re; finite.
 * @param im_std Standard uncertainty of the imaginary part, in the unit of re; finite, not negative.
 * @returns One row: amplitude, its uncertainty, phase in radians, its uncertainty. The two parts are independent.
 */
export function amplitude_phase(
  re: number,
  re_std: number,
  im: number,
  im_std: number,
): number[][] {
  return call(() => {
    const r = engine().f64.amplitudePhase(re, re_std, im, im_std);
    return [[r.amp, r.ampStd, r.phase, r.phaseStd]];
  });
}
/**
 * Finds eigenvalues of an upper Hessenberg matrix.
 * @customfunction HESSENBERG_EIGENVALUES
 * @param h Row-major n*n matrix; entries on and above the first subdiagonal finite.
 * @param n Matrix order; integer in 1 to 256.
 * @returns Eigenvalues as rows [re, im], in matrix units.
 */
export function hessenberg_eigenvalues(h: number[][], n: number): number[][] {
  return call(() => {
    integer(n);
    const v = engine().f64.hessenbergEigenvalues(h.flat(), n);
    return Array.from(v.re, (re: number, i: number): number[] => [re, v.im[i] ?? NaN]);
  });
}
/**
 * Samples a/b on second-kind points; b must have no zero.
 * @customfunction SERIES_QUOTIENT
 * @param a Series on [-1, 1]; 1 to 4097 finite coefficients.
 * @param b Series on [-1, 1]; 1 to 4097 finite coefficients.
 * @param out Output coefficient count; integer in 1 to 4097.
 * @returns Coefficients as a column in result units.
 */
export function series_quotient(a: number[][], b: number[][], out: number): number[][] {
  return call(() => column(engine().f64.seriesQuotient(a.flat(), b.flat(), integer(out))));
}
/**
 * Samples f(g(x)) on second-kind points; g must map into [-1, 1].
 * @customfunction SERIES_COMPOSE
 * @param f Series on [-1, 1]; 1 to 4097 finite coefficients.
 * @param g Series on [-1, 1]; 1 to 4097 finite coefficients.
 * @param out Output coefficient count; integer in 1 to 4097.
 * @returns Coefficients as a column in result units.
 */
export function series_compose(f: number[][], g: number[][], out: number): number[][] {
  return call(() => column(engine().f64.seriesCompose(f.flat(), g.flat(), integer(out))));
}
