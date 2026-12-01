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
  name = "ChebError";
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
 * @param {WebAssembly.Exports} wasm
 * @returns {ChebError}
 */
function readError(wasm) {
  const memory = /** @type {WebAssembly.Memory} */ (wasm.memory);
  const address = /** @type {number} */ (wasm.rm_cheb_wasm_error_ptr());
  const view = new DataView(memory.buffer, address);
  const expected = Number(view.getBigUint64(0, true));
  const found = Number(view.getBigUint64(8, true));
  const status = view.getInt32(16, true);
  const input = textAt(memory, address + 20, 28);
  const reason = textAt(memory, address + 48, 80);
  const codeAddress = /** @type {number} */ (wasm.rm_cheb_wasm_status_name(status));
  const code = textAt(memory, codeAddress);
  return new ChebError(status, code, input, reason, expected, found);
}

/**
 * @param {WebAssembly.Exports} wasm
 * @returns {Float64Array}
 */
function copyResult(wasm) {
  const length = /** @type {number} */ (wasm.rm_cheb_wasm_result_len());
  if (length === 0) return new Float64Array(0);
  const address = /** @type {number} */ (wasm.rm_cheb_wasm_result_ptr());
  const memory = /** @type {WebAssembly.Memory} */ (wasm.memory);
  const view = new Float64Array(memory.buffer, address, length);
  return new Float64Array(view);
}

/**
 * @param {WebAssembly.Exports} wasm
 * @param {{ callbacks: Function[], caught: unknown }} slot
 * @param {readonly string[]} names
 * @param {"f64" | "f32"} kind
 * @param {string} name
 * @param {ArrayLike<number>} args
 * @param {((value: number) => number) | undefined} fn
 * @returns {Float64Array}
 */
function callWasm(wasm, slot, names, kind, name, args, fn) {
  const number = names.indexOf(name);
  const needsFn = name === "from_fn" || name === "from_fn_adaptive";
  if (number < 0) throw badCall("unknown function");
  if (needsFn) {
    if (typeof fn !== "function") throw badCall("missing function");
  } else if (fn !== undefined) {
    throw badCall("unexpected function");
  }
  const input = Array.from(args);
  let pushed = false;
  try {
    let count = input.length;
    if (needsFn) {
      slot.callbacks.push(fn);
      pushed = true;
      count += 1;
    }
    const memory = /** @type {WebAssembly.Memory} */ (wasm.memory);
    const address = /** @type {number} */ (wasm.rm_cheb_wasm_args(count));
    if (count > 0) {
      const view = new Float64Array(memory.buffer, address, count);
      if (needsFn) view[0] = slot.callbacks.length - 1;
      view.set(input, needsFn ? 1 : 0);
    }
    slot.caught = null;
    const status = /** @type {number} */ (
      kind === "f32" ? wasm.rm_cheb_wasm_call_f32(number) : wasm.rm_cheb_wasm_call(number)
    );
    if (slot.caught !== null) {
      const error = slot.caught;
      slot.caught = null;
      throw error;
    }
    if (status !== 0) throw readError(wasm);
    return copyResult(wasm);
  } finally {
    if (pushed) slot.callbacks.pop();
  }
}

/**
 * @param {WebAssembly.Exports} wasm
 * @param {{ callbacks: Function[], caught: unknown }} slot
 * @param {readonly string[]} names
 * @param {"f64" | "f32"} kind
 */
function functions(wasm, slot, names, kind) {
  const call = (name, args, fn) => callWasm(wasm, slot, names, kind, name, args, fn);
  const one = (name, args) => call(name, args)[0];
  return Object.freeze({
    call,
    chebyshevPointsFirst: (n) => call("chebyshev_points_first", [n]),
    chebyshevPointsSecond: (n) => call("chebyshev_points_second", [n]),
    valuesToCoeffs: (values) => call("values_to_coeffs", Array.from(values)),
    coeffsToValues: (coeffs) => call("coeffs_to_values", Array.from(coeffs)),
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
    roots: (a, b, coeffs) => call("roots", [a, b, ...Array.from(coeffs)]),
    fromFn: (fn, a, b, n) => call("from_fn", [a, b, n], fn),
    fromFnAdaptive: (fn, a, b, tol, cap = 4097) => call("from_fn_adaptive", [a, b, tol, cap, cap], fn),
    evalSeries: (coeffs, x) => one("eval_series", [x, ...Array.from(coeffs)]),
    evalSeriesOn: (a, b, coeffs, t) => one("eval_series_on", [a, b, t, ...Array.from(coeffs)]),
    barycentricEval: (values, x) => one("barycentric_eval", [x, ...Array.from(values)]),
    barycentricEvalFirst: (values, x) => one("barycentric_eval_first", [x, ...Array.from(values)]),
    definiteIntegral: (a, b, coeffs) => one("definite_integral", [a, b, ...Array.from(coeffs)]),
    hessenbergEigenvalues: (h, n) => {
      const out = call("hessenberg_eigenvalues", [n, ...Array.from(h)]);
      return { re: out.slice(0, n), im: out.slice(n) };
    },
  });
}

/**
 * Instantiate the module and return named functions.
 * `source` is an `ArrayBuffer`, a typed array, or a `WebAssembly.Module`.
 * The wrapper computes no number. Every number comes from the module.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} source
 * @returns {Promise<{
 *   version: string,
 *   exports: WebAssembly.Exports,
 *   functionNames: readonly string[],
 *   testFunctionNames: readonly string[],
 *   testFunction: (name: string, type: "f64" | "f32") => (t: number) => number,
 *   f64: ReturnType<typeof functions>,
 *   f32: ReturnType<typeof functions>,
 * }>}
 */
export async function load(source) {
  /** @type {{ callbacks: Function[], caught: unknown }} */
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
  const compiled = await WebAssembly.instantiate(source, imports);
  const instance = compiled instanceof WebAssembly.Instance ? compiled : compiled.instance;
  const wasm = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (wasm.memory);
  const count = /** @type {number} */ (wasm.rm_cheb_wasm_function_count());
  const functionNames = [];
  for (let index = 0; index < count; index += 1) {
    const address = /** @type {number} */ (wasm.rm_cheb_wasm_function_name(index));
    functionNames.push(textAt(memory, address));
  }
  const names = Object.freeze(functionNames);
  const version = textAt(memory, /** @type {number} */ (wasm.rm_cheb_wasm_version()));
  return Object.freeze({
    version,
    exports: wasm,
    functionNames: names,
    testFunctionNames,
    testFunction(name, type) {
      const index = testFunctionNames.indexOf(name);
      if (index < 0 || (type !== "f64" && type !== "f32")) throw badCall("unknown test function");
      if (type === "f64") return (t) => wasm.rm_cheb_wasm_test_function(index, t);
      return (t) => wasm.rm_cheb_wasm_test_function_f32(index, t);
    },
    f64: functions(wasm, slot, names, "f64"),
    f32: functions(wasm, slot, names, "f32"),
  });
}
