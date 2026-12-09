// The npm page wasm/js/README.md: the Node example runs and prints what its comments say,
// the sections are in order, every link is absolute https, and no line names the old repository.
// Run after the WebAssembly build: node --test wasm/tests/readme.mjs
// The module: RICEMATH_CHEB_WASM, else target/wasm/ricemath_cheb_wasm.wasm, else wasm/js/cheb.wasm.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const js = fileURLToPath(new URL("../js/", import.meta.url));
const root = fileURLToPath(new URL("../../", import.meta.url));
const readme = readFileSync(join(js, "README.md"), "utf8");
const lines = readme.split("\n");

const SECTIONS = [
  "# @ricemath/cheb",
  "## Install",
  "## Example (Node)",
  "## Example (browser)",
  "## Functions",
  "## Errors",
  "## Numbers and accuracy",
  "## Documentation",
  "## Licence",
];

/** Headings outside code blocks. */
function headings() {
  let fenced = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith("```")) fenced = !fenced;
    else if (!fenced && line.startsWith("#")) found.push(line);
  }
  return found;
}

test("README sections are in the order of the row", () => {
  assert.deepEqual(headings(), SECTIONS);
});

test("every link of the README starts with https://", () => {
  const bad = [];
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith("https://")) bad.push(`line ${i + 1}: ${m[1]}`);
    }
    for (const m of line.matchAll(/<(\w+:\/\/[^>]*)>/g)) {
      if (!m[1].startsWith("https://")) bad.push(`line ${i + 1}: ${m[1]}`);
    }
  });
  assert.deepEqual(bad, []);
});

test("no line of the README names ricemath-cheb-rust", () => {
  const bad = [];
  lines.forEach((line, i) => {
    if (line.includes("ricemath-cheb-rust")) bad.push(`line ${i + 1}: ${line}`);
  });
  assert.deepEqual(bad, [], "these README lines name ricemath-cheb-rust");
});

test("the first Node example runs and prints the output of its comments", () => {
  const start = lines.indexOf("## Example (Node)");
  assert(start >= 0);
  const open = lines.findIndex((l, i) => i > start && l.startsWith("```js"));
  assert(open > start);
  const close = lines.findIndex((l, i) => i > open && l.startsWith("```"));
  assert(close > open);
  const code = lines.slice(open + 1, close);
  // The expected output is the text after "// " on each console.log line, in order.
  const expected = code
    .filter((l) => l.startsWith("console.log("))
    .map((l) => {
      const m = l.match(/\);\s*\/\/ (.*)$/);
      assert(m, `console.log line has no output comment: ${l}`);
      return m[1];
    });
  assert(expected.length >= 2);

  const candidates = [
    process.env.RICEMATH_CHEB_WASM,
    join(root, "target/wasm/ricemath_cheb_wasm.wasm"),
    join(js, "cheb.wasm"),
  ].filter(Boolean);
  const wasm = candidates.find((p) => existsSync(p));
  assert(wasm, "no built module: build the WebAssembly module first");

  // A copy of the package files in a temporary folder, so the example runs as an installed package would.
  const dir = mkdtempSync(join(tmpdir(), "ricemath-cheb-readme-"));
  try {
    for (const name of ["cheb.js", "package.json"]) copyFileSync(join(js, name), join(dir, name));
    copyFileSync(wasm, join(dir, "cheb.wasm"));
    writeFileSync(
      join(dir, "example.mjs"),
      code.join("\n").replace('from "@ricemath/cheb"', 'from "./cheb.js"') + "\n",
    );
    const out = execFileSync(process.execPath, [join(dir, "example.mjs")], { encoding: "utf8" });
    assert.deepEqual(out.trimEnd().split("\n"), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
