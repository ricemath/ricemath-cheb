import { load } from "../../wasm/js/cheb.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as fn from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const functions = {
  VALUES_TO_COEFFS_FAST: fn.values_to_coeffs_fast,
  VALUES_FIRST_TO_COEFFS_FAST: fn.values_first_to_coeffs_fast,
  COEFFS_TO_VALUES_FAST: fn.coeffs_to_values_fast,
  COEFFS_TO_VALUES_FIRST_FAST: fn.coeffs_to_values_first_fast,
  FAST_WORK_LEN: fn.fast_work_len,
  AMPLITUDE_PHASE: fn.amplitude_phase,
  SERIES_ADD: fn.series_add,
  SERIES_MULTIPLY: fn.series_multiply,
  SERIES_MULTIPLY_X: fn.series_multiply_x,
  SERIES_FROM_MONOMIAL: fn.series_from_monomial,
  SERIES_TO_MONOMIAL: fn.series_to_monomial,
  DERIVATIVE: fn.derivative,
  INTEGRAL: fn.integral,
  DEFINITE_INTEGRAL: fn.definite_integral,
  DERIVATIVE_AT: fn.derivative_at,
  INTEGRAL_BETWEEN: fn.integral_between,
  EVAL_SERIES_ON: fn.eval_series_on,
  ROOTS: fn.roots,
  SERIES_EXTREMA: fn.series_extrema,
  DERIVATIVE_N: fn.derivative_n,
  CLENSHAW_CURTIS_WEIGHTS: fn.clenshaw_curtis_weights,
  FEJER_WEIGHTS: fn.fejer_weights,
  CHEBYSHEV_POINTS_FIRST: fn.chebyshev_points_first,
  CHEBYSHEV_POINTS_SECOND: fn.chebyshev_points_second,
  BARYCENTRIC_WEIGHTS_FIRST: fn.barycentric_weights_first,
  BARYCENTRIC_WEIGHTS_SECOND: fn.barycentric_weights_second,
  EVAL_SERIES: fn.eval_series,
  BARYCENTRIC_EVAL: fn.barycentric_eval,
  BARYCENTRIC_EVAL_FIRST: fn.barycentric_eval_first,
  BARYCENTRIC_DERIVATIVE: fn.barycentric_derivative,
  BARYCENTRIC_DERIVATIVE_FIRST: fn.barycentric_derivative_first,
  VALUES_TO_COEFFS: fn.values_to_coeffs,
  COEFFS_TO_VALUES: fn.coeffs_to_values,
  VALUES_FIRST_TO_COEFFS: fn.values_first_to_coeffs,
  COEFFS_TO_VALUES_FIRST: fn.coeffs_to_values_first,
  HESSENBERG_EIGENVALUES: fn.hessenberg_eigenvalues,
  SERIES_QUOTIENT: fn.series_quotient,
  SERIES_COMPOSE: fn.series_compose,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_cheb_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  setErrorFactory(
    (code, message): Error =>
      new CustomFunctions.Error(
        { "#NUM!": codes.invalidNumber, "#N/A": codes.notAvailable, "#VALUE!": codes.invalidValue }[
          code
        ],
        message,
      ),
  );
  for (const [id, func] of Object.entries(functions)) CustomFunctions.associate(id, func);
});
