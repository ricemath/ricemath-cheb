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
