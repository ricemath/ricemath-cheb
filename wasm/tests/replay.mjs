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
      // Two outputs may follow each other: the default one, then `--uncertainty-cases`.
      assert.match(line, /^END [0-9]+$/);
      end = (end ?? 0) + Number(line.slice(4));
      continue;
    }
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
  assert.equal(m.functionNames.length, 46);
  // The minimax functions are replayed below on tests/data/remez.tsv, not on the common fixture lines.
  const remez = new Set(["minimax", "minimax_weighted", "minimax_work_len"]);
  for (const type of ["f64", "f32"]) for (const name of m.functionNames) {
    if (!remez.has(name) && !coverage[type].has(name)) failures.push(`${type} ${name}: no R line`);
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
  {
    const rows = (await readFile(new URL("../../tests/data/remez.tsv", import.meta.url), "utf8")).split("\n").filter(l => l && !l.startsWith("#"));
    let used = 0;
    for (const line of rows) {
      const [kind, a, b, n, e, coeffs] = line.split("\t"), degree = Number(n), eRef = Number(e);
      if (kind !== "exp" && kind !== "exp_rel") continue;
      const r = kind === "exp" ? m.f64.minimax(Math.exp, Number(a), Number(b), degree, 1e-8)
        : m.f64.minimaxWeighted(Math.exp, t => Math.exp(-t), Number(a), Number(b), degree, 1e-8);
      assert(Math.abs(r.levelledError - eRef) <= 2e-8 * eRef + 5e-14, line);
      assert(r.maxError >= eRef - 1e-8 * eRef - 5e-14, line);
      assert.equal(r.coeffs.length, degree + 1);
      coeffs.split(",").forEach((c, k) => assert(Math.abs(r.coeffs[k] - Number(c)) <= 1e-7 * eRef + 5e-14, `${line} c[${k}]`));
      used += 1; checks += 1;
    }
    assert(used >= 16);
    equal(m.f64.minimaxWorkLen(2), 30);
    // One invalid input, and an error in a callback: neither crosses the C call as a trap.
    assert.throws(() => m.f64.minimax(Math.exp, -1, 1, 51), e => e instanceof ChebError && e.status === 2);
    assert.throws(() => m.f64.minimax(() => { throw new RangeError("callback"); }, -1, 1, 2), e => e instanceof RangeError);
    assert.throws(() => m.f64.minimaxWeighted(Math.exp, undefined, -1, 1, 2), e => e instanceof ChebError && e.status === 100);
    checks += 3;
  }
  const eigen = m.f64.hessenbergEigenvalues([0, -1, 1, 0], 2);
  equal(array(eigen.re), [0, 0]);
  equal(array(eigen.im), [-1, 1]);
  for (const type of ["f64", "f32"]) {
    const f = m[type], fn = m.testFunction("line", type);
    equal(f.evalSeriesOn(0, 2, [1, 2, 3], 0.5), f.call("eval_series_on", [0, 2, 0.5, 1, 2, 3])[0]);
    equal(array(f.integral(0, 2, [1, 2, 3])), array(f.call("integral", [0, 2, 1, 2, 3])));
    equal(array(f.seriesMultiply([1, 2], [3, 4], 3)), array(f.call("series_multiply", [3, 2, 1, 2, 3, 4])));
    equal(array(f.roots(-1, 1, [-0.5, 0, 1])), array(f.call("roots", [-1, 1, -0.5, 0, 1])));
    equal(array(f.fromFnAdaptive(fn, 0, 2, 0.001, 33)), array(f.call("from_fn_adaptive", [0, 2, 0.001, 33, 33], fn)));
  }
  assert.throws(() => m.f64.evalSeries([], 0.3), e => e instanceof ChebError && e.status === 5 && e.input === "coeffs");
  checks += 1;
  const cargo = await readFile(new URL("../../Cargo.toml", import.meta.url), "utf8");
  equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
  // Given the fixture tables, the named wrappers of the 16 original names meet the stored O
  // column with the stored bound of each file header (route O, not a core bit comparison).
  const originals = new Set();
  for (const type of ["f64", "f32"]) {
    const f = m[type], suffix = type === "f32" ? "_f32" : "", eps = type === "f32" ? 2 ** -23 : 2 ** -52;
    const table = async base => {
      const lines = (await readFile(new URL(`../../tests/fixtures/${base}${suffix}.tsv`, import.meta.url), "utf8")).split("\n").filter(l => l && !l.startsWith("#"));
      const head = lines[0].split("\t");
      return lines.slice(1).map(l => { const v = l.split("\t"); return Object.fromEntries(head.map((h, i) => [h, v[i]])); });
    };
    const list = s => s === "" || s === "-" ? [] : s.split(",").map(Number);
    const near = (name, got, want, bound, at) => {
      assert.equal(got.length, want.length, `${type} ${name} ${at}: count`);
      for (let j = 0; j < got.length; j++) assert(Math.abs(got[j] - want[j]) <= bound, `${type} ${name} ${at}: index ${j}, ${got[j]} vs ${want[j]}, bound ${bound}`);
      originals.add(name);
    };
    const sets = new Map();
    for (const r of await table("points")) { const key = `${r.kind} ${r.n}`; if (!sets.has(key)) sets.set(key, []); sets.get(key).push(r); }
    for (const [key, rs] of sets) {
      const [kind, n] = key.split(" "), k = Number(rs[0].k) * eps, first = kind === "first";
      near(`chebyshev_points_${kind}`, Array.from(first ? f.chebyshevPointsFirst(Number(n)) : f.chebyshevPointsSecond(Number(n))), rs.map(r => Number(r.x)), k, key);
      near(`barycentric_weights_${kind}`, Array.from(first ? f.barycentricWeightsFirst(Number(n)) : f.barycentricWeightsSecond(Number(n))), rs.map(r => Number(r.w)), k, key);
    }
    for (const r of await table("coeffs")) {
      const first = r.kind === "first", s = Math.sqrt(Number(r.n)), at = `${r.function} ${r.n}`;
      const values = list(r.values), coeffs = list(r.coeffs);
      near(first ? "values_first_to_coeffs" : "values_to_coeffs", Array.from(first ? f.valuesFirstToCoeffs(values) : f.valuesToCoeffs(values)), coeffs, Number(r.k_vc) * eps * Number(r.vscale) * s, at);
      near(first ? "coeffs_to_values_first" : "coeffs_to_values", Array.from(first ? f.coeffsToValuesFirst(coeffs) : f.coeffsToValues(coeffs)), values, Number(r.k_cv) * eps * Number(r.csum) * s, at);
      if (!first) near("from_fn", Array.from(f.fromFn(m.testFunction(r.function, type), Number(r.a), Number(r.b), Number(r.n))), coeffs, Number(r.k_f) * eps * (Number(r.vscale) + Number(r.dscale)) * s, at);
    }
    for (const r of await table("eval")) {
      const a = Number(r.a), b = Number(r.b), t = Number(r.t), c = list(r.coeffs), bound = Number(r.k) * eps * (Number(r.csum) + Number(r.dterm));
      near("eval_series", [f.evalSeries(c, (t - (a + b) / 2) / ((b - a) / 2))], [Number(r.o)], bound, `${r.set} ${t}`);
    }
    for (const r of await table("interp")) {
      const first = r.kind === "first", v = list(r.values), x = Number(r.x);
      near(first ? "barycentric_eval_first" : "barycentric_eval", [first ? f.barycentricEvalFirst(v, x) : f.barycentricEval(v, x)], [Number(r.o)], Number(r.k) * eps * Number(r.lam), `${r.function} ${r.n} ${x}`);
    }
    for (const r of await table("calculus")) {
      if (r.op === "definite_integral") continue;
      near(r.op, Array.from(f[r.op](Number(r.a), Number(r.b), list(r.coeffs))), list(r.o), Number(r.k) * Number(r.unit), r.set);
    }
    for (const r of await table("algebra")) {
      if (r.op !== "add") continue;
      const [x, y] = [list(r.a), list(r.b)];
      near("series_add", Array.from(f.seriesAdd(x, y)), list(r.o), Number(r.k) * Number(r.unit), r.set);
    }
    for (const r of await table("eigen")) {
      const got = f.hessenbergEigenvalues(list(r.h), Number(r.n)), re = list(r.re), im = list(r.im), units = list(r.units), used = re.map(() => false);
      assert.equal(got.re.length, re.length, `${type} eigen ${r.matrix}: count`);
      for (let i = 0; i < re.length; i++) {
        const d = j => Math.hypot(got.re[i] - re[j], got.im[i] - im[j]);
        let best = -1;
        for (let j = 0; j < re.length; j++) if (!used[j] && (best < 0 || d(j) < d(best))) best = j;
        used[best] = true;
        assert(d(best) <= Number(r.k) * units[best], `${type} eigen ${r.matrix} ${i}: distance ${d(best)}`);
      }
      originals.add("hessenberg_eigenvalues");
    }
    for (const r of await table("roots")) {
      if (r.error !== "-") continue;
      const units = list(r.units);
      const got = Array.from(f.roots(Number(r.a), Number(r.b), list(r.coeffs))), want = list(r.roots);
      assert.equal(got.length, Number(r.count), `${type} roots ${r.set}: count`);
      for (let i = 0; i < got.length; i++) assert(Math.abs(got[i] - want[i]) <= Number(r.k) * units[i], `${type} roots ${r.set} ${i}`);
      originals.add("roots");
    }
    for (const r of await table("adaptive")) {
      if (r.error !== "-") continue;
      const a = Number(r.a), b = Number(r.b), c = f.fromFnAdaptive(m.testFunction(r.function, type), a, b, Number(r.tol), Number(r.cap));
      assert(c.length >= Number(r.l_lo) && c.length <= Number(r.l_hi), `${type} adaptive ${r.function}: length ${c.length}`);
      near("from_fn_adaptive", list(r.ts).map(t => f.evalSeriesOn(a, b, c, t)), list(r.fts), Number(r.bound), `${r.function} ${r.tol}`);
    }
  }
  assert.equal(originals.size, 18, `route O originals (the 16 names and both point kinds): ${[...originals].join(",")}`);
  // Given the common rounded stream, dispatch and named wrappers meet O independently.
  const parse = s => s === "" || s === "-" ? [] : s.split(",").map(Number);
  const close = (got, expected, bounds, at) => {
    assert.equal(got.length, expected.length, `${at}: count`);
    for (let j = 0; j < got.length; j++) assert(Math.abs(got[j] - expected[j]) <= bounds[j], `${at}: index ${j}, ${got[j]} vs ${expected[j]}, bound ${bounds[j]}`);
  };
  const rows = async path => (await readFile(new URL(path, import.meta.url), "utf8")).split("\n").filter(l => l && !l.startsWith("#")).map(l => l.split("\t"));
  for (const type of ["f64", "f32"]) {
    const f = m[type], suffix = type === "f32" ? "_f32" : "", covered = new Set();
    const check = (name, args, expected, bounds, actual) => {
      close(Array.from(f.call(name, args)), expected, bounds, `${type} ${name}`);
      close(Array.from(actual), expected, bounds, `${type} wrapper ${name}`);
      covered.add(name);
    };
    for (const r of await rows(`../../tests/data/monomial${suffix}.tsv`)) {
      if (r[1] === "error") continue;
      const name = r[0], c = parse(r[1]);
      const method = name.replace(/_([a-z])/g, (_, x) => x.toUpperCase());
      check(name, c, parse(r[2]), parse(r[3]).map(u => u * Number(r[4])), f[method](c));
    }
    for (const r of await rows(`../../tests/data/calculus2${suffix}.tsv`)) {
      if (r[0] === "integral") continue;
      const [name, a, b, c, u, v, order] = r, coeffs = parse(c), iv = [Number(a), Number(b)];
      if (r[7].includes(":")) {
        const [kind, input] = r[7].split(":");
        const args = name === "derivative_at" ? [...iv, Number(u), ...coeffs] : name === "integral_between" ? [...iv, Number(u), Number(v), ...coeffs] : [...iv, Number(order), ...coeffs];
        assert.throws(() => f.call(name, args), e => e instanceof ChebError && e.status === ({ EmptySlice: 5, InvalidInput: 1 })[kind] && e.input === input);
        continue;
      }
      let args, actual;
      if (name === "derivative_at") { args = [...iv, Number(u), ...coeffs]; actual = [f.derivativeAt(...iv, coeffs, Number(u))]; }
      else if (name === "integral_between") { args = [...iv, Number(u), Number(v), ...coeffs]; actual = [f.integralBetween(...iv, coeffs, Number(u), Number(v))]; }
      else { args = [...iv, Number(order), ...coeffs]; actual = f.derivativeN(...iv, coeffs, Number(order)); }
      const expected = parse(r[7]);
      check(name, args, expected, expected.map(() => Number(r[9]) * Number(r[10])), actual);
    }
    for (const r of await rows(`../../tests/data/quad_weights${suffix}.tsv`)) {
      if (r[2].includes(":")) continue;
      for (const [name, col, method] of [["clenshaw_curtis_weights", 2, "clenshawCurtisWeights"], ["fejer_weights", 4, "fejerWeights"]]) {
        const expected = parse(r[col]);
        check(name, [Number(r[1])], expected, expected.map(() => Number(r[6]) * Number(r[7])), f[method](Number(r[1])));
      }
    }
    for (const r of await rows(`../../tests/data/quotient_compose${suffix}.tsv`)) {
      if (r[4] === "error") continue;
      const a = parse(r[1]), b = parse(r[2]), n = Number(r[3]), expected = parse(r[4]);
      check(r[0], [n, a.length, ...a, ...b], expected, expected.map(() => Number(r[6]) * Number(r[7])), r[0] === "series_quotient" ? f.seriesQuotient(a, b, n) : f.seriesCompose(a, b, n));
    }
    for (const r of await rows(`../../tests/data/extrema${suffix}.tsv`)) {
      if (r[5].includes(":")) continue;
      const c = parse(r[3]), expected = parse(r[5]), actual = f.seriesExtrema(Number(r[1]), Number(r[2]), c);
      const bounds = expected.map((_, j) => j % 2 ? Number(r[7]) : (r[9] === "True" ? Number(r[8]) : Infinity));
      check(r[0], [Number(r[1]), Number(r[2]), ...c], expected, bounds, actual);
    }
    for (const r of await rows(`../../tests/data/bary_derivative${suffix}.tsv`)) {
      if (r[0] === "error") continue;
      for (const first of [false, true]) {
        const c = parse(r[first ? 4 : 2]), nodes = first ? f.chebyshevPointsFirst(c.length) : f.chebyshevPointsSecond(c.length);
        for (const query of r[first ? 5 : 3].split(";")) {
          const q = query.split(","), x = q[0].startsWith("n") ? nodes[Number(q[0].slice(1))] : Number(q[0]);
          const name = first ? "barycentric_derivative_first" : "barycentric_derivative";
          const actual = first ? f.barycentricDerivativeFirst(c, x) : f.barycentricDerivative(c, x);
          check(name, [x, ...c], [Number(q[1])], [Number(q[2]) * Number(q[3])], [actual]);
        }
      }
    }
    assert.equal(covered.size, 13, `${type}: extension coverage`);
    // These core categories are reachable through the dispatch argument layout.
    for (const [name, args, fn, status, input] of [
      ["eval_series", [NaN, 1], undefined, 1, "x"],
      ["chebyshev_points_first", [4098], undefined, 2, "out"],
      ["eval_series", [0], undefined, 5, "coeffs"],
      ["from_fn_adaptive", [-1, 1, 2 ** -40, 33, 33], Math.abs, 6, ""],
      ["from_fn_adaptive", [-1, 1, 0.001, 33, 1], x => x, 4, "work"],
    ]) assert.throws(() => f.call(name, args, fn), e => e instanceof ChebError && e.status === status && e.input === input, `${type} error ${status}`);
    assert.throws(() => f.call("unknown", []), e => e instanceof ChebError && e.status === 100);
    let freshCount = 0;
    for (const r of (await rows("../../tests/sverif/generated/fresh_points.tsv")).slice(1)) {
      if (r[1] !== type) continue;
      const [name] = r, n = Number(r[2]), x = Number(r[5]), c = parse(r[6]), c2 = parse(r[7]);
      const points = name.startsWith("chebyshev_points");
      const args = points ? [n] : name === "series_multiply" ? [n, c.length, ...c, ...c2] : name === "eval_series_on" ? [Number(r[3]), Number(r[4]), x, ...c] : [Number(r[3]), Number(r[4]), ...c];
      const result = f.call(name, args), got = result[points || name === "series_multiply" ? x : 0];
      const eps = type === "f32" ? 2 ** -23 : 2 ** -52;
      close([got], [Number(r[8])], [points ? 4 * eps : 16 * eps * Number(r[9])], `${type} fresh ${name}`);
      assert.equal(result.length, points || name === "series_multiply" ? n : 1);
      freshCount++;
    }
    assert.equal(freshCount, 143);
  }
  console.log(`wasm replay: ${count} calls with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
