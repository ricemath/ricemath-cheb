import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../js/cheb.js";

const cheb = await load(await readFile(process.env.RICEMATH_CHEB_WASM ?? "target/wasm/ricemath_cheb_wasm.wasm"));

test("Given a rounded ratio form, when 2^53 + 1 is passed, then it throws", () => {
  assert.equal(typeof cheb.f64.evalSeriesRatio, "function");
  assert.throws(() => cheb.f64.evalSeriesRatio([1n], 2n ** 53n + 1n), RangeError);
});
