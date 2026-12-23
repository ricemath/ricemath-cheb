import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { test } from "node:test";
const root = resolve(import.meta.dirname, "../..");
const read = (file: string): string => readFileSync(file, "utf8");
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [resolve(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
}
function copy(): string {
  mkdirSync(resolve(root, "target"), { recursive: true });
  const dir = mkdtempSync(resolve(root, "target/excel-test-"));
  cpSync(resolve(root, "excel"), resolve(dir, "excel"), { recursive: true });
  return dir;
}
await test("Given JSDoc, when checked, then 38 scalar and matrix functions match", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const text = read(resolve(root, "excel/generated/functions.json"));
  const metadata = JSON.parse(text) as {
    functions: {
      id: string;
      result: { dimensionality: string };
      parameters: { name: string; optional?: boolean }[];
    }[];
  };
  assert.equal(metadata.functions.length, 38);
  assert.ok(metadata.functions.some((fn): boolean => fn.result.dimensionality === "matrix"));
  assert.ok(metadata.functions.some((fn): boolean => fn.result.dimensionality === "scalar"));
  for (const id of ["VALUES_TO_COEFFS", "COEFFS_TO_VALUES", "EVAL_SERIES"]) {
    const parameter = metadata.functions.find((fn): boolean => fn.id === id)?.parameters.at(-1);
    assert.equal(parameter?.name, "std_dev");
    assert.equal(parameter.optional, true);
  }
  assert.ok(text.endsWith("\n"));
});
await test("Given changed param text, when checked, then drift names the function without writing", (): void => {
  const dir = copy();
  const source = resolve(dir, "excel/src/functions.ts");
  const generated = resolve(dir, "excel/generated/functions.json");
  const before = read(generated);
  writeFileSync(source, read(source).replace("@param a Chebyshev", "@param a Updated Chebyshev"));
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /SERIES_ADD.*line/);
  assert.equal(read(generated), before);
});
await test("Given missing descriptions, when generated, then the function is named", (): void => {
  for (const [from, to] of [
    ["Adds two series on the same interval.", ""],
    ["@param a Chebyshev coefficients, c_0 first; 1 to 4097 finite values.", "@param a"],
  ]) {
    const dir = copy();
    const source = resolve(dir, "excel/src/functions.ts");
    writeFileSync(source, read(source).replace(from ?? "", to ?? ""));
    assert.match(String(run(dir, "functions-json").stderr), /SERIES_ADD/);
  }
});
await test("Given manifest errors, when checked, then namespace, resources and XML fail", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ["CHEB", "WRONG"],
    ["excel/src/register.js", "missing.js"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.2.0", "0.2.0.0"],
    ["</OfficeApp>", "</OfficeApp><"],
    ["ProviderName>", "1ProviderName>"],
  ]) {
    const dir = copy();
    const file = resolve(dir, "excel/manifest.xml");
    writeFileSync(file, read(file).replace(from ?? "", to ?? ""));
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given runtime map, when loaded, then every metadata id has one function", async (): Promise<void> => {
  Object.assign(globalThis, {
    Office: {
      onReady: (callback: unknown): void => {
        assert.equal(typeof callback, "function");
      },
    },
  });
  const { functions } = await import("../src/register.ts");
  const metadata = JSON.parse(read(resolve(root, "excel/generated/functions.json"))) as {
    functions: { id: string }[];
  };
  assert.deepEqual(
    Object.keys(functions).sort(),
    metadata.functions.map((fn): string => fn.id).sort(),
  );
  assert.ok(Object.values(functions).every((fn): boolean => typeof fn === "function"));
});
