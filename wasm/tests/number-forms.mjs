import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../js/cheb.js";

const cheb = await load(await readFile(process.env.RICEMATH_CHEB_WASM ?? "target/wasm/ricemath_cheb_wasm.wasm"));

test("Given a rounded ratio form, when 2^53 + 1 is passed, then it throws", () => {
  assert.equal(typeof cheb.f64.evalSeriesRatio, "function");
  assert.throws(() => cheb.f64.evalSeriesRatio([1n], 2n ** 53n + 1n), RangeError);
});

const table = (await readFile(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8")).trim().split("\n");
const columns = table.shift().split("\t");
const rows = table.map((line) => Object.fromEntries(line.split("\t").map((value, i) => [columns[i], value])));
const camel = (name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

// The register examples use Rust slices, output buffers and intervals. The JS binding owns output buffers.
function example(row) {
  const pieces = row.example.split(/,(?![^\[]*\])/).map((s) => s.trim());
  const args = [];
  for (const piece of pieces) {
    if (piece.startsWith("&mut") || piece.includes("MinimaxOptions")) continue;
    if (piece === "Interval::unit()") args.push(-1, 1);
    else if (piece.startsWith("|")) args.push((x) => piece.includes("x * x") ? x * x : x);
    else if (piece.startsWith("&[")) args.push(piece.slice(2, -1).split(",").map((v) => Number(v.replace(/_f(?:32|64)/g, ""))));
    else if (piece !== "") args.push(Number(piece.replace(/_f(?:32|64)/g, "")));
  }
  // These rows have no real input example. Supply their dimension or callback.
  if (row.example === "") {
    if (row.function === "hessenberg_eigenvalues") return [[1, 0, 0, 2], 2];
    if (row.function === "from_fn") return [(x) => x * x, -1, 1, 3];
    if (row.function === "minimax_weighted") return [(x) => x, () => 1, -1, 1, 1];
    return [3];
  }
  if (["series_multiply", "series_quotient", "series_compose"].includes(row.function)) args.push(3);
  if (row.function === "from_fn_adaptive") args.push(33);
  if (row.function === "minimax") return [args[0], -1, 1, 1];
  return args;
}

// Ratios preserve the small decimal examples exactly as input fractions.
function fraction(value) {
  if (Number.isInteger(value)) return BigInt(value);
  const den = 10 ** Math.max(0, value.toString().split(".")[1]?.length ?? 0);
  return { num: BigInt(Math.round(value * den)), den: BigInt(den) };
}

function mapInput(value, convert) {
  return Array.isArray(value) ? value.map(convert) : convert(value);
}

function roundResult(value) {
  if (typeof value === "number") return Math.fround(value);
  if (value instanceof Float64Array) return Float64Array.from(value, Math.fround);
  return Object.fromEntries(Object.entries(value).map(([key, v]) => [key, typeof v === "string" ? v : roundResult(v)]));
}

test("Given a registered form, when coverage runs, then its method and example agree with the plain form", () => {
  for (const row of rows) {
    const name = camel(row.function);
    const args = example(row);
    for (const [suffix, column] of [["F32", "f32"], ["Ratio", "ratio"], ["I64", "integer"]]) {
      for (const kind of ["f64", "f32"]) {
        const member = `${name}${suffix}`;
        if (row[column] === "-") {
          assert.equal(cheb[kind][member], undefined, `unregistered ${member}`);
          continue;
        }
        assert.equal(typeof cheb[kind][member], "function", `missing ${kind}.${member}`);
        const single = suffix === "F32";
        // Only these parameters are counts, not real inputs.
        const signature = { from_fn_adaptive: [4], derivative_n: [3], series_multiply: [2], series_quotient: [2], series_compose: [2], hessenberg_eigenvalues: [1], minimax: [3], minimax_weighted: [4] };
        const counts = signature[row.function] ?? (row.f64 === "-" ? [0] : []);
        const inputs = args.map((value, i) => {
          if (counts.includes(i) || typeof value === "function") return value;
          return mapInput(value, single ? Math.fround : suffix === "Ratio" ? fraction : (v) => BigInt(Math.trunc(v)));
        });
        const plain = inputs.map((value) => {
          if (typeof value === "function") return single ? (x) => Math.fround(value(Math.fround(x))) : value;
          const convert = (v) => typeof v === "bigint" ? Number(v) : typeof v === "object" ? Number(v.num) / Number(v.den) : v;
          return Array.isArray(value) ? value.map(convert) : convert(value);
        });
        const outcome = (fn, input) => {
          try { return { value: fn(...input) }; }
          catch (error) { return { error: error.code ?? error.name }; }
        };
        const reference = outcome(cheb[single ? "f32" : "f64"][name], plain);
        const actual = outcome(cheb[kind][member], inputs);
        assert.deepEqual(actual, reference, member);
        if (reference.error) continue;
        const expected = reference.value;
        assert.deepEqual(cheb[kind][member](...inputs), expected, member);
        if (single) assert.deepEqual(expected, roundResult(expected), `${member} has f32 results`);
      }
    }
  }
});

test("Given invalid number inputs, when a form is called, then it rejects loss and invalid ranges", () => {
  const f = cheb.f64;
  assert.throws(() => f.evalSeriesRatio([1n], { num: 1n, den: 0n }), RangeError);
  for (const x of [2n ** 63n, -(2n ** 63n) - 1n, 2n ** 53n + 1n]) {
    assert.throws(() => f.evalSeriesRatio([x], 0n), RangeError);
    assert.throws(() => f.evalSeriesRatio([1n], { num: x, den: 1n }), RangeError);
    assert.throws(() => f.evalSeriesRatio([1n], { num: 1n, den: x }), RangeError);
    assert.throws(() => f.evalSeriesI64([1n], x), RangeError);
  }
  assert.throws(() => f.evalSeriesRatio([1], 0n), TypeError);
  assert.throws(() => f.evalSeriesRatio([1n], { num: 1n, den: 2 }), TypeError);
  assert.throws(() => f.evalSeriesF32([1e40], 0), RangeError);
  assert.throws(() => f.evalSeriesF32([1], 1e40), RangeError);
  assert.throws(() => f.fromFnF32(() => 1e40, -1, 1, 3), RangeError);
  const values = [1.1, 2.2, 3.3];
  const before = values.slice();
  f.evalSeriesF32(values, 0.1);
  assert.deepEqual(values, before);
  assert.equal(f.evalSeriesRatio([1n, { num: 2n, den: 1n }, 3n], { num: 1n, den: 2n }), 0.5);
  assert.equal(f.evalSeriesF32([1.1, 2.2], 0.1), f.evalSeriesF32(values.slice(0, 2), 0.1));
});


test("Given optional uncertainties, when F32 is used, then the native f32 overload is kept", () => {
  for (const name of ["valuesToCoeffs", "coeffsToValues", "evalSeries"]) {
    for (const std of [0.1, [0.1, 0.2, 0.3]]) {
      const input = [1.1, 2.2, 3.3];
      const args = name === "evalSeries" ? [input, 0.1, std] : [input, std];
      const rounded = args.map((v) => Array.isArray(v) ? v.map(Math.fround) : Math.fround(v));
      assert.deepEqual(cheb.f64[name + "F32"](...args), cheb.f32[name](...rounded));
    }
  }
});

test("Given a callback in a ratio form, when called, then it keeps double precision", () => {
  const fn = () => 1.123456789;
  assert.deepEqual(cheb.f64.fromFnAdaptiveRatio(fn, -1n, 1n, { num: 1n, den: 1000000000000n }, 33),
    cheb.f64.fromFnAdaptive(fn, -1, 1, 1e-12, 33));
});
