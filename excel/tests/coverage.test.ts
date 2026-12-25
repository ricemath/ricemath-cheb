import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

// A C name (without the prefix) with no Excel function of its own, and the reason.
const exceptions: Record<string, string> = {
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
  const missing: string[] = [];
  for (const name of names) {
    if (name in exceptions) continue;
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
