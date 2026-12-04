import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { load, ChebError } from "../js/cheb.js";

try {
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [{ module: "env", name: "rm_cheb_host", kind: "function" }]);
  const m = await load(module);
  const view = new DataView(new ArrayBuffer(8));
  const bits = x => { view.setFloat64(0, x); return view.getBigUint64(0).toString(16).padStart(16, "0"); };
  const number = s => { assert.match(s, /^[0-9a-f]{16}$/); view.setBigUint64(0, BigInt(`0x${s}`)); return view.getFloat64(0); };
  const failures = [];
  const coverage = { f64: new Set(), f32: new Set() };
  const counts = { f64: 0, f32: 0 };
  let count = 0, end;
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    if (line.startsWith("END ")) {
      assert.equal(end, undefined, "duplicate END");
      assert.match(line, /^END [0-9]+$/);
      end = Number(line.slice(4));
      continue;
    }
    assert.equal(end, undefined, "record after END");
    const fields = line.split("\t");
    assert.equal(fields.length, 9, "record field count");
    const [tag, type, name, at, test, encoded, wanted, results, input] = fields;
    assert.equal(tag, "R");
    assert(Object.hasOwn(coverage, type), "unknown float type");
    assert(m.functionNames.includes(name), `unknown routine ${name}`);
    assert.match(wanted, /^\d+$/);
    count += 1;
    counts[type] += 1;
    coverage[type].add(name);
    try {
      const args = encoded === "" ? [] : encoded.split(",").map(number);
      const fn = name === "from_fn" || name === "from_fn_adaptive" ? m.testFunction(test, type) : undefined;
      let actual, error;
      try { actual = m[type].call(name, args, fn); }
      catch (e) { if (!(e instanceof ChebError)) throw e; error = e; }
      assert.equal(error?.status ?? 0, Number(wanted), "status");
      if (error) assert.equal(error.input, input === "-" ? "" : input, "error input");
      else assert.deepEqual(Array.from(actual, bits), results === "" ? [] : results.split(","), "result bits or count");
    } catch (error) { failures.push(`${type} ${name} ${at}: ${error.message}`); }
  }
  assert.equal(count, end, "END count");
  assert.equal(m.functionNames.length, 34);
  for (const type of ["f64", "f32"]) for (const name of m.functionNames) {
    if (!coverage[type].has(name)) failures.push(`${type} ${name}: no R line`);
  }
  if (failures.length) {
    console.error(failures.slice(0, 20).join("\n"));
    throw new Error(`${failures.length} replay differences`);
  }
  let checks = 0;
  const equal = (a, b) => { assert.deepEqual(a, b); checks += 1; };
  const array = x => Array.from(x);
  equal(array(m.f64.chebyshevPointsSecond(3)), [-1, 0, 1]);
  equal(m.f64.evalSeries([1, 2, 3], 1), 6);
  equal(array(m.f64.fromFn(t => t, 0, 2, 2)), [1, 1]);
  const eigen = m.f64.hessenbergEigenvalues([0, -1, 1, 0], 2);
  equal(array(eigen.re), [0, 0]);
  equal(array(eigen.im), [-1, 1]);
  for (const type of ["f64", "f32"]) {
    const f = m[type], fn = m.testFunction("line", type);
    for (const [name, args, actual] of [
      ["series_to_monomial", [1, 0.5, 0.5], f.seriesToMonomial([1, 0.5, 0.5])],
      ["derivative_at", [-1, 1, 0.25, 1, 0.5, 0.5], [f.derivativeAt(-1, 1, [1, 0.5, 0.5], 0.25)]],
      ["derivative_n", [-1, 1, 2, 1, 0.5, 0.5], f.derivativeN(-1, 1, [1, 0.5, 0.5], 2)],
      ["integral_between", [-1, 1, -0.5, 0.25, 1, 0.5, 0.5], [f.integralBetween(-1, 1, [1, 0.5, 0.5], -0.5, 0.25)]],
      ["clenshaw_curtis_weights", [3], f.clenshawCurtisWeights(3)],
      ["fejer_weights", [3], f.fejerWeights(3)],
      ["barycentric_derivative", [0.25, 1, 0.5, 0.5], [f.barycentricDerivative([1, 0.5, 0.5], 0.25)]],
      ["barycentric_derivative_first", [0.25, 1, 0.5, 0.5], [f.barycentricDerivativeFirst([1, 0.5, 0.5], 0.25)]],
      ["series_extrema", [-1, 1, 1, 0.5, 0.5], f.seriesExtrema(-1, 1, [1, 0.5, 0.5])],
      ["series_quotient", [3, 3, 1, 0.5, 0.5, 2], f.seriesQuotient([1, 0.5, 0.5], [2], 3)],
      ["series_compose", [3, 3, 1, 0.5, 0.5, 0, 1], f.seriesCompose([1, 0.5, 0.5], [0, 1], 3)],
    ]) equal(Array.from(actual, bits), Array.from(f.call(name, args), bits));

    equal(f.evalSeriesOn(0, 2, [1, 2, 3], 0.5), f.call("eval_series_on", [0, 2, 0.5, 1, 2, 3])[0]);
    equal(array(f.integral(0, 2, [1, 2, 3])), array(f.call("integral", [0, 2, 1, 2, 3])));
    equal(array(f.seriesMultiply([1, 2], [3, 4], 3)), array(f.call("series_multiply", [3, 2, 1, 2, 3, 4])));
    equal(array(f.seriesMultiplyX([1, 2])), array(f.call("series_multiply_x", [1, 2])));
    equal(array(f.seriesFromMonomial([1, 2, 3])), array(f.call("series_from_monomial", [1, 2, 3])));
    equal(array(f.roots(-1, 1, [-0.5, 0, 1])), array(f.call("roots", [-1, 1, -0.5, 0, 1])));
    equal(array(f.fromFnAdaptive(fn, 0, 2, 0.001, 33)), array(f.call("from_fn_adaptive", [0, 2, 0.001, 33, 33], fn)));
  }
  assert.throws(() => m.f64.evalSeries([], 0.3), e => e instanceof ChebError && e.status === 5 && e.input === "coeffs");
  checks += 1;
  const cargo = await readFile(new URL("../../Cargo.toml", import.meta.url), "utf8");
  equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
  console.log(`wasm replay: ${count} calls with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
