import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cheb.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cells = number[][];
type Binding = (...args: (number | Cells)[]) => number | Cells;
const bindings = functions as unknown as Record<string, Binding | undefined>;

function splitArguments(text: string): string[] {
  const parts: string[] = [];
  let depth = 0,
    start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text.charAt(i);
    if (c === "{") depth++;
    else if (c === "}") depth--;
    else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((part: string): string => part.trim());
}
function parseArgument(text: string): number | Cells {
  if (!text.startsWith("{")) return Number(text);
  const rows = text.slice(1, -1).split(";");
  return rows.map((row: string): number[] => row.split(",").map(Number));
}
function show(value: number): string {
  if (Object.is(value, -0)) return "-0";
  return String(Number(value.toPrecision(12)));
}
function render(value: number | Cells): string {
  if (typeof value === "number") return show(value);
  const rows = value.map((row: number[]): string => row.map(show).join(","));
  return `{${rows.join(";")}}`;
}
function run(formula: string): string {
  const match = /^=CHEB\.([A-Z_]+)\((.*)\)$/.exec(formula);
  assert.ok(match, `not a formula: ${formula}`);
  const binding = bindings[(match[1] ?? "").toLowerCase()];
  assert.ok(binding, `no function for ${formula}`);
  try {
    return render(binding(...splitArguments(match[2] ?? "").map(parseArgument)));
  } catch (error) {
    assert.ok(error instanceof Error);
    return error.message.split(":")[0] ?? "";
  }
}

await test("Given the Excel page, when each example runs through the add-in code, then its output equals the block after it", async (): Promise<void> => {
  const path = process.env.RICEMATH_CHEB_WASM;
  assert.ok(path, "RICEMATH_CHEB_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  const page = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
  for (const name of Object.keys(functions)) {
    assert.ok(page.includes(`### \`${name.toUpperCase()}\``), `missing section for ${name}`);
  }
  const pairs = [...page.matchAll(/```excel\n([^`]*)\n```\s*```text\n([^`]*)\n```/g)];
  assert.ok(pairs.length >= 30, "too few examples on the page");
  for (const pair of pairs) {
    assert.equal(run(pair[1] ?? ""), pair[2], pair[1]);
  }
});
await test("Given a changed result, when the example runs, then it differs from the page", (): void => {
  assert.notEqual(run("=CHEB.CHEBYSHEV_POINTS_FIRST(0)"), "0");
});
