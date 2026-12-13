import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cheb.js";
import { digits } from "../examples/example.ts";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

type Value = number | number[][];
type Formula = (...args: Value[]) => Value;

function splitArgs(text: string): string[] {
  const parts: string[] = [];
  let depth = 0,
    start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const ch = text.charAt(i);
    if (ch === "{") depth += 1;
    if (ch === "}") depth -= 1;
    if (ch === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((part: string): string => part.trim());
}
function parseArg(text: string): Value {
  if (!text.startsWith("{")) return Number(text);
  const rows = text.slice(1, -1).split(";");
  return rows.map((row: string): number[] => row.split(",").map(Number));
}
function show(value: number): string {
  return digits(Object.is(value, -0) ? 0 : value);
}
/** Run one formula like `=CHEB.EVAL_SERIES({1,2},0.5)` and print it as the page does. */
function run(name: string, argText: string): string {
  const table = fn as unknown as Record<string, Formula | undefined>;
  const func = table[name.toLowerCase()];
  assert.ok(func, `unknown function ${name}`);
  try {
    const result = func(...splitArgs(argText).map(parseArg));
    const rows = typeof result === "number" ? [[result]] : result;
    return rows.map((row: number[]): string => row.map(show).join(" ")).join("\n");
  } catch (error) {
    assert.ok(error instanceof Error);
    return error.message.split(":")[0] ?? "";
  }
}

const path = process.env.RICEMATH_CHEB_WASM;
assert.ok(path, "RICEMATH_CHEB_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
const page = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
const blocks = [...page.matchAll(/```excel\n=CHEB\.(\w+)\((.*)\)\n```\n```text\n([\s\S]*?)```/g)];

await test("every function of the page has an example", (): void => {
  const names = new Set(blocks.map((block): string | undefined => block[1]));
  assert.ok(names.size >= 32, `only ${String(names.size)} functions have an example`);
});
await test("each example of docs/excel.md gives the printed result", (): void => {
  for (const block of blocks) {
    const [, name = "", args = "", shown = ""] = block;
    assert.equal(run(name, args), shown.trimEnd(), `example ${name}(${args}) differs`);
  }
});
await test("a changed value is found", (): void => {
  assert.notEqual(run("EVAL_SERIES", "{1,2,3}, 0.5"), "0");
  assert.equal(run("CHEBYSHEV_POINTS_SECOND", "0"), "#NUM!");
});
