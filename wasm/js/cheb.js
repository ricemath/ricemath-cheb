import { numberForms } from "./number-forms.js";

/**
 * Status codes of the WebAssembly module.
 * `BAD_CALL` is status 100 from this boundary.
 * @type {Readonly<{
 *   OK: 0,
 *   INVALID_INPUT: 1,
 *   TOO_LARGE: 2,
 *   LENGTH_MISMATCH: 3,
 *   SLICE_TOO_SHORT: 4,
 *   EMPTY_SLICE: 5,
 *   NO_CONVERGENCE: 6,
 *   NULL_POINTER: 7,
 *   PANIC: 8,
 *   UNKNOWN_ERROR: 9,
 *   BAD_CALL: 100,
 * }>}
 */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  TOO_LARGE: 2,
  LENGTH_MISMATCH: 3,
  SLICE_TOO_SHORT: 4,
  EMPTY_SLICE: 5,
  NO_CONVERGENCE: 6,
  NULL_POINTER: 7,
  PANIC: 8,
  UNKNOWN_ERROR: 9,
  BAD_CALL: 100,
});

/**
 * A failed module call, or a rejected call that did not enter the module.
 */
export class ChebError extends Error {
  /** @override */
  name = "ChebError";
  /** @type {number} */
  status;
  /** @type {string} */
  code;
  /** @type {string} */
  input;
  /** @type {string} */
  reason;
  /** @type {number} */
  expected;
  /** @type {number} */
  found;
  /**
   * @param {number} status
   * @param {string} code
   * @param {string} input
   * @param {string} reason
   * @param {number} expected
   * @param {number} found
   */
  constructor(status, code, input, reason, expected, found) {
    const texts = [];
    if (input !== "") texts.push(input);
    if (reason !== "") texts.push(reason);
    const head = `${code} (status ${status})`;
    super(texts.length === 0 ? head : `${head}: ${texts.join(": ")}`);
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.expected = expected;
    this.found = found;
  }
}

/**
 * The exports of the module, typed once.
 * @typedef {{
 *   memory: WebAssembly.Memory,
 *   rm_cheb_wasm_error_ptr: () => number,
 *   rm_cheb_wasm_status_name: (status: number) => number,
 *   rm_cheb_wasm_result_len: () => number,
 *   rm_cheb_wasm_result_ptr: () => number,
 *   rm_cheb_wasm_args: (count: number) => number,
 *   rm_cheb_wasm_call: (number: number) => number,
 *   rm_cheb_wasm_call_f32: (number: number) => number,
 *   rm_cheb_wasm_function_count: () => number,
 *   rm_cheb_wasm_function_name: (index: number) => number,
 *   rm_cheb_wasm_version: () => number,
 *   rm_cheb_wasm_test_function: (index: number, t: number) => number,
 *   rm_cheb_wasm_test_function_f32: (index: number, t: number) => number,
 * }} Raw
 */

/**
 * @typedef {ArrayLike<number>} Nums
 * @typedef {(value: number) => number} Host
 * @typedef {{ callbacks: Host[], caught: unknown }} Slot
 */

/**
 * The named functions of one float type.
 * @typedef {{
 *   call: (name: string, args: Nums, fn?: Host | Host[]) => Float64Array,
 *   chebyshevPointsFirst: (n: number) => Float64Array,
 *   chebyshevPointsSecond: (n: number) => Float64Array,
 *   valuesToCoeffs: (values: Nums, stdDev?: Nums | number) => Float64Array | Uncertain,
 *   coeffsToValues: (coeffs: Nums, stdDev?: Nums | number) => Float64Array | Uncertain,
 *   valuesToCoeffsFast: (values: Nums) => Float64Array,
 *   valuesFirstToCoeffsFast: (values: Nums) => Float64Array,
 *   coeffsToValuesFast: (coeffs: Nums) => Float64Array,
 *   coeffsToValuesFirstFast: (coeffs: Nums) => Float64Array,
 *   fastWorkLen: (n: number) => number,
 *   minimax: (fn: Host, a: number, b: number, degree: number, tol?: number, maxIter?: number) => Minimax,
 *   minimaxWeighted: (fn: Host, w: Host, a: number, b: number, degree: number, tol?: number, maxIter?: number) => Minimax,
 *   minimaxWorkLen: (degree: number) => number,
 *   amplitudePhase: (re: number, reStd: number, im: number, imStd: number) => {amp: number, ampStd: number, phase: number, phaseStd: number},
 *   valuesFirstToCoeffs: (values: Nums) => Float64Array,
 *   coeffsToValuesFirst: (coeffs: Nums) => Float64Array,
 *   barycentricWeightsFirst: (n: number) => Float64Array,
 *   barycentricWeightsSecond: (n: number) => Float64Array,
 *   derivative: (a: number, b: number, coeffs: Nums) => Float64Array,
 *   integral: (a: number, b: number, coeffs: Nums) => Float64Array,
 *   seriesMultiplyX: (coeffs: Nums) => Float64Array,
 *   seriesFromMonomial: (a: Nums) => Float64Array,
 *   seriesToMonomial: (coeffs: Nums) => Float64Array,
 *   derivativeAt: (a: number, b: number, coeffs: Nums, t: number) => number,
 *   derivativeN: (a: number, b: number, coeffs: Nums, m: number) => Float64Array,
 *   integralBetween: (a: number, b: number, coeffs: Nums, u: number, v: number) => number,
 *   clenshawCurtisWeights: (n: number) => Float64Array,
 *   fejerWeights: (n: number) => Float64Array,
 *   barycentricDerivative: (values: Nums, x: number) => number,
 *   barycentricDerivativeFirst: (values: Nums, x: number) => number,
 *   seriesExtrema: (a: number, b: number, coeffs: Nums) => Float64Array,
 *   seriesQuotient: (a: Nums, b: Nums, n: number) => Float64Array,
 *   seriesCompose: (f: Nums, g: Nums, n: number) => Float64Array,
 *   seriesAdd: (x: Nums, y: Nums) => Float64Array,
 *   seriesMultiply: (x: Nums, y: Nums, outLen: number) => Float64Array,
 *   roots: (a: number, b: number, coeffs: Nums) => Float64Array,
 *   fromFn: (fn: Host, a: number, b: number, n: number) => Float64Array,
 *   fromFnAdaptive: (fn: Host, a: number, b: number, tol: number, cap?: number) => Float64Array,
 *   evalSeries: (coeffs: Nums, x: number, stdDev?: Nums | number) => number | {value: number, std: number},
 *   evalSeriesOn: (a: number, b: number, coeffs: Nums, t: number) => number,
 *   barycentricEval: (values: Nums, x: number) => number,
 *   barycentricEvalFirst: (values: Nums, x: number) => number,
 *   definiteIntegral: (a: number, b: number, coeffs: Nums) => number,
 *   hessenbergEigenvalues: (h: Nums, n: number) => { re: Float64Array, im: Float64Array },
 * }} Api
 */

/** Names of the fixture test functions, in index order. Typed once. */
const testFunctionNames = Object.freeze([
  "const3",
  "line",
  "poly5",
  "exp",
  "runge",
  "nearpole",
  "abs",
  "osc",
  "nan",
]);

/**
 * @param {string} reason
 * @returns {ChebError}
 */
function badCall(reason) {
  return new ChebError(STATUS.BAD_CALL, "bad_call", "", reason, 0, 0);
}

/**
 * Read a zero-terminated text. A view is made here, after the export that returned `address`.
 * @param {WebAssembly.Memory} memory
 * @param {number} address
 * @param {number} [max]
 * @returns {string}
 */
function textAt(memory, address, max = 256) {
  const room = memory.buffer.byteLength - address;
  const bytes = new Uint8Array(memory.buffer, address, Math.min(max, room));
  let text = "";
  for (let i = 0; i < bytes.length && bytes[i] !== 0; i += 1) {
    text += String.fromCharCode(bytes[i]);
  }
  return text;
}

/**
 * @param {Raw} wasm
 * @returns {ChebError}
 */
function readError(wasm) {
  const memory = wasm.memory;
  const address = wasm.rm_cheb_wasm_error_ptr();
  const view = new DataView(memory.buffer, address);
  const expected = Number(view.getBigUint64(0, true));
  const found = Number(view.getBigUint64(8, true));
  const status = view.getInt32(16, true);
  const input = textAt(memory, address + 20, 28);
  const reason = textAt(memory, address + 48, 80);
  const codeAddress = wasm.rm_cheb_wasm_status_name(status);
  const code = textAt(memory, codeAddress);
  return new ChebError(status, code, input, reason, expected, found);
}

/**
 * @param {Raw} wasm
 * @returns {Float64Array}
 */
function copyResult(wasm) {
  const length = wasm.rm_cheb_wasm_result_len();
  if (length === 0) return new Float64Array(0);
  const address = wasm.rm_cheb_wasm_result_ptr();
  const memory = wasm.memory;
  const view = new Float64Array(memory.buffer, address, length);
  return new Float64Array(view);
}

/**
 * @param {Raw} wasm
 * @param {Slot} slot
 * @param {readonly string[]} names
 * @param {"f64" | "f32"} kind
 * @param {string} name
 * @param {ArrayLike<number>} args
 * @param {Host | Host[] | undefined} fn
 * @returns {Float64Array}
 */
function callWasm(wasm, slot, names, kind, name, args, fn) {
  const number = names.indexOf(name);
  const needsFn = name === "from_fn" || name === "from_fn_adaptive" || name === "minimax" || name === "minimax_weighted";
  const fns = Array.isArray(fn) ? fn : [fn];
  const want = name === "minimax_weighted" ? 2 : 1;
  if (number < 0) throw badCall("unknown function");
  if (needsFn) {
    if (fns.length !== want || fns.some((g) => typeof g !== "function")) throw badCall("missing function");
  } else if (fn !== undefined) {
    throw badCall("unexpected function");
  }
  const input = Array.from(args);
  let pushed = false;
  try {
    let count = input.length;
    if (needsFn) {
      for (const g of fns) slot.callbacks.push(/** @type {Host} */ (g));
      pushed = true;
      count += want;
    }
    const memory = wasm.memory;
    const address = wasm.rm_cheb_wasm_args(count);
    if (count > 0) {
      const view = new Float64Array(memory.buffer, address, count);
      if (needsFn) for (let i = 0; i < want; i += 1) view[i] = slot.callbacks.length - want + i;
      view.set(input, needsFn ? want : 0);
    }
    slot.caught = null;
    const status =
      kind === "f32" ? wasm.rm_cheb_wasm_call_f32(number) : wasm.rm_cheb_wasm_call(number);
    if (slot.caught !== null) {
      const error = slot.caught;
      slot.caught = null;
      throw error;
    }
    if (status !== 0) throw readError(wasm);
    return copyResult(wasm);
  } finally {
    if (pushed) slot.callbacks.length -= want;
  }
}

/** @typedef {{coeffs: Float64Array, levelledError: number, maxError: number, iterations: number, status: "converged" | "rounding_limit"}} Minimax */

/**
 * Split the result list of a `minimax` call: the coefficients, then four numbers.
 * @param {Float64Array} r
 * @param {number} degree
 * @returns {Minimax}
 */
function minimaxResult(r, degree) {
  const n = degree + 1;
  return {
    coeffs: r.slice(0, n),
    levelledError: r[n],
    maxError: r[n + 1],
    iterations: r[n + 2],
    status: r[n + 3] === 0 ? "converged" : "rounding_limit",
  };
}

/** @typedef {{value: Float64Array, std: Float64Array}} Uncertain */

/**
 * @param {number | ArrayLike<number>} stdDev one value for all samples, or one for each sample
 * @returns {number[]}
 */
function stdList(stdDev) {
  return typeof stdDev === "number" ? [stdDev] : Array.from(stdDev);
}

/**
 * Run a `_u` function: the argument list is the sample count, the samples and the std_dev list.
 * @param {Api["call"]} call
 * @param {string} name
 * @param {number[]} x
 * @param {number | ArrayLike<number>} stdDev
 * @returns {Uncertain}
 */
function withStd(call, name, x, stdDev) {
  const out = call(name, [x.length, ...x, ...stdList(stdDev)]);
  return { value: out.slice(0, x.length), std: out.slice(x.length) };
}

/**
 * @param {Raw} wasm
 * @param {Slot} slot
 * @param {readonly string[]} names
 * @param {"f64" | "f32"} kind
 */
function functions(wasm, slot, names, kind) {
  /** @type {(name: string, args: Nums, fn?: Host | Host[]) => Float64Array} */
  const call = (name, args, fn) => callWasm(wasm, slot, names, kind, name, args, fn);
  /**
   * @param {string} name
   * @param {Nums} args
   * @returns {number}
   */
  const one = (name, args) => call(name, args)[0];
  return Object.freeze(/** @satisfies {Api} */ ({
    call,
    chebyshevPointsFirst: (n) => call("chebyshev_points_first", [n]),
    chebyshevPointsSecond: (n) => call("chebyshev_points_second", [n]),
    valuesToCoeffs: (values, stdDev) => stdDev === undefined
      ? call("values_to_coeffs", Array.from(values))
      : withStd(call, "values_to_coeffs_u", Array.from(values), stdDev),
    coeffsToValues: (coeffs, stdDev) => stdDev === undefined
      ? call("coeffs_to_values", Array.from(coeffs))
      : withStd(call, "coeffs_to_values_u", Array.from(coeffs), stdDev),
    valuesToCoeffsFast: (values) => call("values_to_coeffs_fast", Array.from(values)),
    valuesFirstToCoeffsFast: (values) => call("values_first_to_coeffs_fast", Array.from(values)),
    coeffsToValuesFast: (coeffs) => call("coeffs_to_values_fast", Array.from(coeffs)),
    coeffsToValuesFirstFast: (coeffs) => call("coeffs_to_values_first_fast", Array.from(coeffs)),
    fastWorkLen: (n) => one("fast_work_len", [n]),
    minimax: (fn, a, b, degree, tol = 1e-3, maxIter = 60) => minimaxResult(call("minimax", [a, b, degree, tol, maxIter], fn), degree),
    minimaxWeighted: (fn, w, a, b, degree, tol = 1e-3, maxIter = 60) =>
      minimaxResult(call("minimax_weighted", [a, b, degree, tol, maxIter], [fn, w]), degree),
    minimaxWorkLen: (degree) => one("minimax_work_len", [degree]),
    amplitudePhase: (re, reStd, im, imStd) => {
      const r = call("amplitude_phase", [re, reStd, im, imStd]);
      return { amp: r[0], ampStd: r[1], phase: r[2], phaseStd: r[3] };
    },
    valuesFirstToCoeffs: (values) => call("values_first_to_coeffs", Array.from(values)),
    coeffsToValuesFirst: (coeffs) => call("coeffs_to_values_first", Array.from(coeffs)),
    barycentricWeightsFirst: (n) => call("barycentric_weights_first", [n]),
    barycentricWeightsSecond: (n) => call("barycentric_weights_second", [n]),
    derivative: (a, b, coeffs) => call("derivative", [a, b, ...Array.from(coeffs)]),
    integral: (a, b, coeffs) => call("integral", [a, b, ...Array.from(coeffs)]),
    seriesAdd: (x, y) => {
      const left = Array.from(x);
      const right = Array.from(y);
      return call("series_add", [left.length, ...left, ...right]);
    },
    seriesMultiply: (x, y, outLen) => {
      const left = Array.from(x);
      const right = Array.from(y);
      return call("series_multiply", [outLen, left.length, ...left, ...right]);
    },
    seriesMultiplyX: (coeffs) => call("series_multiply_x", Array.from(coeffs)),
    seriesFromMonomial: (a) => call("series_from_monomial", Array.from(a)),
    seriesToMonomial: (coeffs) => call("series_to_monomial", Array.from(coeffs)),
    derivativeAt: (a, b, coeffs, t) => one("derivative_at", [a, b, t, ...Array.from(coeffs)]),
    derivativeN: (a, b, coeffs, m) => call("derivative_n", [a, b, m, ...Array.from(coeffs)]),
    integralBetween: (a, b, coeffs, u, v) => one("integral_between", [a, b, u, v, ...Array.from(coeffs)]),
    clenshawCurtisWeights: (n) => call("clenshaw_curtis_weights", [n]),
    fejerWeights: (n) => call("fejer_weights", [n]),
    barycentricDerivative: (values, x) => one("barycentric_derivative", [x, ...Array.from(values)]),
    barycentricDerivativeFirst: (values, x) => one("barycentric_derivative_first", [x, ...Array.from(values)]),
    seriesExtrema: (a, b, coeffs) => call("series_extrema", [a, b, ...Array.from(coeffs)]),
    seriesQuotient: (a, b, n) => call("series_quotient", [n, a.length, ...Array.from(a), ...Array.from(b)]),
    seriesCompose: (f, g, n) => call("series_compose", [n, f.length, ...Array.from(f), ...Array.from(g)]),
    roots: (a, b, coeffs) => call("roots", [a, b, ...Array.from(coeffs)]),
    fromFn: (fn, a, b, n) => call("from_fn", [a, b, n], fn),
    fromFnAdaptive: (fn, a, b, tol, cap = 4097) => call("from_fn_adaptive", [a, b, tol, cap, cap], fn),
    evalSeries: (coeffs, x, stdDev) => {
      if (stdDev === undefined) return one("eval_series", [x, ...Array.from(coeffs)]);
      const c = Array.from(coeffs);
      const r = call("eval_series_u", [x, c.length, ...c, ...stdList(stdDev)]);
      return { value: r[0], std: r[1] };
    },
    evalSeriesOn: (a, b, coeffs, t) => one("eval_series_on", [a, b, t, ...Array.from(coeffs)]),
    barycentricEval: (values, x) => one("barycentric_eval", [x, ...Array.from(values)]),
    barycentricEvalFirst: (values, x) => one("barycentric_eval_first", [x, ...Array.from(values)]),
    definiteIntegral: (a, b, coeffs) => one("definite_integral", [a, b, ...Array.from(coeffs)]),
    hessenbergEigenvalues: (h, n) => {
      const out = call("hessenberg_eigenvalues", [n, ...Array.from(h)]);
      return { re: out.slice(0, n), im: out.slice(n) };
    },
  }));
}

/** File name of the module packaged next to this file (made by wasm/build-npm.sh). */
const packagedWasm = "cheb.wasm";

/**
 * Read the packaged module: node:fs/promises in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function readPackaged() {
  const url = new URL(packagedWasm, import.meta.url);
  if (url.protocol === "file:") {
    // Names in variables: the lint config has no Node types, and a browser bundler skips them.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    /** @type {{ readFile: (path: string) => Promise<ArrayBufferView> }} */
    const fs = await import(fsName);
    /** @type {{ fileURLToPath: (url: URL) => string }} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw badCall(`cannot fetch ${packagedWasm}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate the module and return named functions.
 * `source` is an `ArrayBuffer`, a typed array, or a `WebAssembly.Module`. With no `source`,
 * the module file `cheb.wasm` packaged next to this file is loaded.
 * Numerical routines run in the module. Number forms convert their inputs in JavaScript.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{
 *   version: string,
 *   exports: WebAssembly.Exports,
 *   functionNames: readonly string[],
 *   testFunctionNames: readonly string[],
 *   testFunction: (name: string, type: "f64" | "f32") => (t: number) => number,
 *   f64: Api & ReturnType<typeof numberForms>,
 *   f32: Api & ReturnType<typeof numberForms>,
 * }>}
 */
export async function load(source) {
  /** @type Slot */
  const slot = { callbacks: [], caught: null };
  const imports = {
    env: {
      /**
       * @param {number} handle
       * @param {number} t
       * @returns {number}
       */
      rm_cheb_host(handle, t) {
        try {
          return Number(slot.callbacks[handle >>> 0](t));
        } catch (error) {
          slot.caught = error;
          return NaN;
        }
      },
    },
  };
  const compiled = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(source ?? (await readPackaged()), imports)
  );
  const instance = compiled instanceof WebAssembly.Instance ? compiled : compiled.instance;
  const wasm = /** @type {Raw} */ (/** @type {unknown} */ (instance.exports));
  const memory = wasm.memory;
  const count = wasm.rm_cheb_wasm_function_count();
  const functionNames = [];
  for (let index = 0; index < count; index += 1) {
    const address = wasm.rm_cheb_wasm_function_name(index);
    functionNames.push(textAt(memory, address));
  }
  const names = Object.freeze(functionNames);
  const version = textAt(memory, wasm.rm_cheb_wasm_version());
  const double = functions(wasm, slot, names, "f64");
  const single = functions(wasm, slot, names, "f32");
  const forms = numberForms(double, single);
  return Object.freeze({
    version,
    exports: instance.exports,
    functionNames: names,
    testFunctionNames,
    /**
     * @param {string} name
     * @param {"f64" | "f32"} type
     * @returns {(t: number) => number}
     */
    testFunction(name, type) {
      const index = testFunctionNames.indexOf(name);
      if (index < 0 || (type !== "f64" && type !== "f32")) throw badCall("unknown test function");
      if (type === "f64") return (t) => wasm.rm_cheb_wasm_test_function(index, t);
      return (t) => wasm.rm_cheb_wasm_test_function_f32(index, t);
    },
    f64: Object.freeze({ ...double, ...forms }),
    f32: Object.freeze({ ...single, ...forms }),
  });
}
