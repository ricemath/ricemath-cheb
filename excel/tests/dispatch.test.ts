import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { ChebError, load, STATUS } from "../../wasm/js/cheb.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  amplitude_phase,
  values_to_coeffs_fast,
  coeffs_to_values_fast,
  values_first_to_coeffs_fast,
  coeffs_to_values_first_fast,
  fast_work_len,
  values_to_coeffs,
  coeffs_to_values,
  eval_series,
  series_add,
  series_multiply,
  series_multiply_x,
  series_from_monomial,
} from "../src/functions.ts";

await test("engine requires setEngine", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_CHEB_WASM;
assert.ok(path, "RICEMATH_CHEB_WASM must name the wasm module");
const cheb = await load(await readFile(path));
setEngine(cheb);
await test("algebra columns equal wrapper bits, including short and long products", (): void => {
  const a = [
    [1, -0],
    [2, -3],
  ];
  const b = [[-2], [0.5]];
  const column = (values: Float64Array): number[][] =>
    Array.from(values, (x: number): number[] => [x]);
  assert.deepEqual(series_add(a, b, 4), column(cheb.f64.seriesAdd(a.flat(), b.flat())));
  for (const n of [1, 4, 7]) {
    assert.deepEqual(
      series_multiply(a, b, n),
      column(cheb.f64.seriesMultiply(a.flat(), b.flat(), n)),
    );
  }
  assert.deepEqual(series_multiply_x(a, 5), column(cheb.f64.seriesMultiplyX(a.flat())));
  assert.deepEqual(series_from_monomial(a, 4), column(cheb.f64.seriesFromMonomial(a.flat())));
});
await test("invalid inputs name the input and lengths are checked", (): void => {
  assert.throws((): unknown => series_add([[NaN]], [[1]], 1), /#NUM!.*a/);
  for (const n of [NaN, Infinity, 1.5, 0, 4098]) {
    assert.throws((): unknown => series_multiply([[1]], [[1]], n), /#NUM!.*out/);
  }
  assert.throws((): unknown => series_add([[1]], [[1]], 2), /#VALUE!.*out/);
  assert.throws((): unknown => series_multiply_x([[1]], 1), /#VALUE!.*out/);
  assert.throws((): unknown => series_from_monomial([[1]], 2), /#VALUE!.*out/);
});
await test("constant and maximum length results equal wrapper bits", (): void => {
  for (const values of [[-0], [1], Array<number>(4097).fill(0)]) {
    const input = [values];
    assert.deepEqual(
      series_multiply_x(input, values.length + 1).flat(),
      Array.from(cheb.f64.seriesMultiplyX(values)),
    );
    assert.deepEqual(
      series_from_monomial(input, values.length).flat(),
      Array.from(cheb.f64.seriesFromMonomial(values)),
    );
  }
  assert.throws((): unknown => series_multiply_x([[]], 1), /#NUM!.*coeffs/);
  assert.throws((): unknown => series_from_monomial([[Infinity]], 1), /#NUM!.*a/);
});
await test("Given invalid std_dev, when each uncertain function runs, then an input error names std_dev", (): void => {
  const calls = [
    (std: number[][]): unknown => values_to_coeffs([[1, 2]], 2, std),
    (std: number[][]): unknown => coeffs_to_values([[1, 2]], 2, std),
    (std: number[][]): unknown => eval_series([[1, 2]], 0.5, std),
  ];
  for (const invoke of calls) {
    for (const std of [[[-1]], [[NaN]], [[Infinity]], [[-Infinity]], [[]], [[0, 0, 0]]]) {
      assert.throws((): unknown => invoke(std), /#(?:NUM|VALUE)!.*std_dev/);
    }
  }
});
await test("Given scalar or zero std_dev, when propagated, then values keep their bits and zero uncertainty stays zero", (): void => {
  const values = [[-0, 2, 3]];
  for (const transform of [values_to_coeffs, coeffs_to_values]) {
    const plain = transform(values, 3).flat();
    const zero = transform(values, 3, [[0]]);
    assert.deepEqual(
      zero.map((row): number => row[0] ?? NaN),
      plain,
    );
    assert.deepEqual(
      zero.map((row): number => row[1] ?? NaN),
      [0, 0, 0],
    );
    assert.deepEqual(transform(values, 3, [[0.1]]), transform(values, 3, [[0.1, 0.1, 0.1]]));
  }
  assert.deepEqual(eval_series(values, 0.5, [[0]]), [[eval_series(values, 0.5), 0]]);
});
await test("Given fast transforms above the direct limit, when called, then the wrapper bits and limits are kept", (): void => {
  const input = [Array<number>(4098).fill(1)];
  const transforms = [
    [values_to_coeffs_fast, (input: number[]): Float64Array => cheb.f64.valuesToCoeffsFast(input)],
    [
      values_first_to_coeffs_fast,
      (input: number[]): Float64Array => cheb.f64.valuesFirstToCoeffsFast(input),
    ],
    [coeffs_to_values_fast, (input: number[]): Float64Array => cheb.f64.coeffsToValuesFast(input)],
    [
      coeffs_to_values_first_fast,
      (input: number[]): Float64Array => cheb.f64.coeffsToValuesFirstFast(input),
    ],
  ] as const;
  for (const [binding, wrapper] of transforms) {
    assert.deepEqual(binding(input, 4098).flat(), Array.from(wrapper(input.flat())));
    assert.throws((): unknown => binding([[1]], 2), /#VALUE!.*out/);
    assert.throws((): unknown => binding([[NaN]], 1), /#NUM!/);
  }
  assert.equal(fast_work_len(4098), cheb.f64.fastWorkLen(4098));
  for (const n of [0, 1.5, Infinity, 16777217]) {
    assert.throws((): unknown => fast_work_len(n), /#NUM!/);
  }
});
await test("Given a complex reading within its uncertainty, when amplitude and phase run, then an input error replaces a number", (): void => {
  assert.throws((): unknown => amplitude_phase(0, 0, 0, 0), /#NUM!/);
  assert.throws((): unknown => amplitude_phase(1, 2, 0, 0), /#NUM!/);
  assert.throws((): unknown => amplitude_phase(3, -1, 4, 0), /#NUM!/);
});
await test("error mapping and custom factory preserve other exceptions", (): void => {
  const other = new Error("other");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    (error: unknown): boolean => error === other,
  );
  for (const status of [STATUS.INVALID_INPUT, STATUS.EMPTY_SLICE, STATUS.NO_CONVERGENCE]) {
    const code = status === STATUS.NO_CONVERGENCE ? "#VALUE!" : "#NUM!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new ChebError(status, "test", "a", "bad", 0, 0);
        }),
      new RegExp(`${code}.*a`),
    );
  }
  setErrorFactory(
    (code: string, message: string): Error => new Error(`custom ${code}: ${message}`),
  );
  assert.throws((): unknown => series_add([[NaN]], [[1]], 1), /custom #NUM!.*a/);
});
