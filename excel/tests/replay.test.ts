import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cheb.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixture, numbers, results } from "./lib/fixtures.ts";

type Argument = number | number[][];
type Binding = (...args: Argument[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding | undefined>;
const customName = (member: string): string =>
  member.replace(/[A-Z]/g, (letter: string): string => `_${letter.toLowerCase()}`);
function requireBindings(members: string[], available: typeof bindings): void {
  for (const member of members) {
    if (
      ["call", "fromFn", "fromFnAdaptive", "minimax", "minimaxWeighted", "minimaxWorkLen"].includes(
        member,
      )
    )
      continue;
    // Number forms use bigint or single precision. Worksheet functions use double precision.
    const form = /^(.*)(F32|Ratio|I64)$/.exec(member);
    if (form && members.includes(form[1] ?? "")) continue;
    const name = customName(member);
    assert.equal(typeof available[name], "function", `missing custom function for ${member}`);
  }
}
await test("Given an unbound wrapper member, coverage fails and names it", (): void => {
  assert.throws((): void => {
    requireBindings(["derivativeAt"], {});
  }, /derivativeAt/);
  assert.throws((): void => {
    requireBindings(["orphanRatio"], {});
  }, /orphanRatio/);
});
await test("Given absent fields and signed zero bits, decoding preserves their meaning", (): void => {
  assert.deepEqual(numbers("-"), []);
  assert.deepEqual(numbers(""), []);
  assert.deepEqual(numbers(bits(-0)).map(bits), [bits(-0)]);
  assert.throws((): number[] => numbers("0x-"));
});
function binaryArguments(name: string, a: number[]): Argument[] {
  const range = (values: number[]): number[][] => [values];
  const offset = name === "series_add" ? 1 : 2;
  const n = a[offset - 1] ?? 0;
  const left = a.slice(offset, offset + n),
    right = a.slice(offset + n);
  return [
    range(left),
    range(right),
    name === "series_add" ? Math.max(n, right.length) : (a[0] ?? 0),
  ];
}
function newArguments(name: string, a: number[]): Argument[] | undefined {
  const range = (values: number[]): number[][] => [values];
  if (name === "fast_work_len") return [a[0] ?? 0];
  if (name === "amplitude_phase") return a;
  if (name.endsWith("_u")) {
    const evalSeries = name === "eval_series_u";
    const offset = evalSeries ? 2 : 1;
    const n = a[offset - 1] ?? 0;
    return [
      range(a.slice(offset, offset + n)),
      evalSeries ? (a[0] ?? 0) : n,
      range(a.slice(offset + n)),
    ];
  }
  return undefined;
}
function argumentsFor(name: string, a: number[]): Argument[] {
  return newArguments(name, a) ?? baseArguments(name, a);
}
function baseArguments(name: string, a: number[]): Argument[] {
  const range = (values: number[]): number[][] => [values];
  const iv = range(a.slice(0, 2));
  if (["series_add", "series_multiply", "series_quotient", "series_compose"].includes(name))
    return binaryArguments(name, a);
  if (name === "hessenberg_eigenvalues") return [range(a.slice(1)), a[0] ?? 0];
  if (name === "derivative_n") return [iv, range(a.slice(3)), a[2] ?? 0, a.length - 3];
  if (["eval_series_on", "derivative_at"].includes(name)) return [iv, range(a.slice(3)), a[2] ?? 0];
  if (name === "integral_between") return [iv, range(a.slice(4)), a[2] ?? 0, a[3] ?? 0];
  if (["derivative", "integral", "definite_integral", "roots", "series_extrema"].includes(name)) {
    const args: Argument[] = [iv, range(a.slice(2))];
    if (name === "derivative" || name === "integral")
      args.push(a.length - 2 + Number(name === "integral"));
    return args;
  }
  if (name.includes("eval") || name.startsWith("barycentric_derivative"))
    return [range(a.slice(1)), a[0] ?? 0];
  if (name.includes("points") || name.includes("weights")) return [a[0] ?? 0];
  return [range(a), a.length + Number(name === "series_multiply_x")];
}

await test("Given native results, every f64 member has a binding and every bound R line has equal bits or an Excel error", async (): Promise<void> => {
  const rows = await results();
  const path = process.env.RICEMATH_CHEB_WASM;
  assert.ok(path, "RICEMATH_CHEB_WASM must name the wasm module");
  const cheb = await load(await readFile(path));
  setEngine(cheb);
  requireBindings(Object.keys(cheb.f64), bindings);
  const covered = new Set<string>(),
    locations = new Set<string>();
  let count = 0,
    unbound = 0;
  for (const row of rows) {
    const [tag, type, name, at, , encoded, status, expected] = row;
    assert.equal(tag, "R");
    if (type !== "f64") continue;
    assert.ok(name && at && encoded !== undefined && expected !== undefined);
    const binding = bindings[name.endsWith("_u") ? name.slice(0, -2) : name];
    if (!binding) {
      unbound++;
      continue;
    }
    if (!locations.has(at)) {
      await fixture(at);
      locations.add(at);
    }
    covered.add(name);
    const invoke = (): number | number[][] => binding(...argumentsFor(name, numbers(encoded)));
    if (status !== "0") {
      const code = status === "1" || status === "5" ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(code),
        `${name} ${at}`,
      );
    } else {
      const value = invoke();
      const flat =
        typeof value === "number"
          ? [value]
          : name === "hessenberg_eigenvalues" || name.endsWith("_u")
            ? [
                ...value.map((r: number[]): number => r[0] ?? NaN),
                ...value.map((r: number[]): number => r[1] ?? NaN),
              ]
            : value.flat();
      assert.deepEqual(flat.map(bits), numbers(expected).map(bits), `${name} ${at}`);
    }
    count++;
  }
  for (const name of ["values_to_coeffs_u", "coeffs_to_values_u", "eval_series_u"]) {
    assert.ok(covered.has(name), `no uncertainty R line for ${name}`);
  }
  for (const name of Object.keys(bindings)) assert.ok(covered.has(name), `no R line for ${name}`);
  console.log(
    `Excel replay: ${String(count)} f64 R lines; ${String(unbound)} callback lines unbound`,
  );
});
