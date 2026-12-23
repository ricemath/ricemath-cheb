import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function numbers(field: string): number[] {
  if (field === "-" || field === "") return [];
  return field.split(",").map((hex: string): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
async function resultFile(path: string): Promise<string[][]> {
  const lines = (await readFile(path, "utf8")).trimEnd().split("\n");
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines.map((line: string): string[] => line.split("\t"));
}
export async function results(): Promise<string[][]> {
  const path = process.env.RICEMATH_CHEB_RESULTS;
  assert.ok(path, "RICEMATH_CHEB_RESULTS must name the native results file");
  const second = process.env.RICEMATH_CHEB_UNCERTAINTY_RESULTS;
  assert.ok(second, "RICEMATH_CHEB_UNCERTAINTY_RESULTS must name the second native results file");
  return [...(await resultFile(path)), ...(await resultFile(second))];
}
export async function fixture(at: string): Promise<string[]> {
  const [file, row] = at.split(":");
  assert.ok(file);
  const text = await readFile(
    new URL(`../../../tests/fixtures/${file}`, import.meta.url),
    "utf8",
  ).catch(async (): Promise<string> =>
    readFile(new URL(`../../../tests/data/${file}`, import.meta.url), "utf8"),
  );
  const lines = text.split("\n");
  const header = lines.find((line: string): boolean => line !== "" && !line.startsWith("#"));
  assert.ok(header);
  const line = lines[Number(row) - 1];
  assert.ok(line && !line.startsWith("#"));
  const fields = line.split("\t");
  assert.ok(fields.length > 0);
  return fields;
}
