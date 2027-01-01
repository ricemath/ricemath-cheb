import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

// A C name (without the prefix) with no Excel function of its own, and the reason.
const exceptions: Record<string, string> = {
  eval_series_batch: "the other languages get the batch calls with a later task",
  eval_series_on_batch: "the other languages get the batch calls with a later task",

  from_fn: "it takes a callback; an Excel function cannot take one",
  from_fn_adaptive: "it takes a callback; an Excel function cannot take one",
  error_kind: "the error carries its kind; the cell shows an Excel error code",
  error_kind_name: "the error carries its kind; the cell shows an Excel error code",
  status_name: "the error carries its status name; the cell shows an Excel error code",
  minimax: "it takes a callback; an Excel function cannot take one",
  minimax_weighted: "it takes callbacks; an Excel function cannot take one",
  minimax_work_len: "it sizes the work array of minimax, which an Excel function cannot call",
  version: "the add-in has its own version in the manifest",
};
// A C name that ends in _u is the base function with its optional std_dev argument.
const exported = functions as unknown as Record<string, unknown>;

function deferredForm(name: string, names: Set<string>, page: string): boolean {
  const match = /^(.*)_(ratio|i64)$/.exec(name);
  if (!match || !names.has(match[1] ?? "")) return false;
  const row = `| excel | *_${match[2] ?? ""} | the forms of this language come with its own task |`;
  return page.split("\n").includes(row);
}

await test("only documented number forms with a plain C function are deferred", (): void => {
  const names = new Set(["eval_series", "eval_series_ratio", "eval_series_i64", "orphan_ratio"]);
  for (const suffix of ["ratio", "i64"]) {
    const row = `| excel | *_${suffix} | the forms of this language come with its own task |`;
    assert.equal(deferredForm(`eval_series_${suffix}`, names, row), true);
    assert.equal(deferredForm(`eval_series_${suffix}`, names, ""), false);
    assert.equal(
      deferredForm(`eval_series_${suffix}`, names, row.replace("its own task", "")),
      false,
    );
    assert.equal(deferredForm(`eval_series_${suffix}`, names, row.replace("excel", "wasm")), false);
    assert.equal(deferredForm(`eval_series_${suffix}`, new Set(), row), false);
    assert.equal(deferredForm("eval_series", names, row), false);
    assert.equal(deferredForm(`orphan_${suffix}`, names, row), false);
  }
});

await test("every C header function is in the Excel folder or has a reason", async (): Promise<void> => {
  const url = new URL("../../capi/include/ricemath_cheb.h", import.meta.url);
  const header = await readFile(url, "utf8");
  const names = new Set<string>();
  for (const m of header.matchAll(/\brm_cheb_([a-z0-9_]+)\(/g)) {
    const name = m[1];
    if (name !== undefined && !name.endsWith("_f32")) names.add(name);
  }
  assert.ok(names.size > 40, "the header lists the functions");
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const page = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  const missing: string[] = [];
  for (const name of names) {
    if (name in exceptions || deferredForm(name, names, page)) continue;
    if (name.endsWith("_u")) {
      const base = name.slice(0, -2);
      const tag = `@customfunction ${base.toUpperCase()}`;
      const block = new RegExp(`${tag}\\n(?:(?! \\*/)[^\\n]*\\n)*? \\* @param std_dev`);
      if (typeof exported[base] !== "function" || !block.test(source)) missing.push(name);
    } else if (typeof exported[name] !== "function") missing.push(name);
  }
  assert.deepEqual(missing, [], `not in the Excel folder: ${missing.join(", ")}`);
  for (const reason of Object.values(exceptions)) assert.ok(reason.length > 10);
});
