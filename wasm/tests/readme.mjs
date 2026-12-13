// The npm page wasm/js/README.md: every example runs and prints what the page shows,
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
  "## Install",
  "## Quick start",
  "## Functions",
  "## Errors",
  "## Number types",
  "## Accuracy",
  "## Release notes",
  "## Help",
  "## Technical notes",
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
  const h = headings();
  assert.equal(h[0], "# @ricemath/cheb, for JavaScript and TypeScript");
  assert.deepEqual(h.filter((l) => l.startsWith("## ")), SECTIONS);
  assert(lines.includes("<!-- user-page -->"));
});

test("every link of the README starts with https://", () => {
  const bad = [];
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith("https://") && !m[1].startsWith("#")) bad.push(`line ${i + 1}: ${m[1]}`);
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

/** Each js block that "Output:" and a text block follow runs, and its output must equal the text block. */
test("each example of the README runs and prints the output that the page shows", () => {
  const candidates = [
    process.env.RICEMATH_CHEB_WASM,
    join(root, "target/wasm/ricemath_cheb_wasm.wasm"),
    join(js, "cheb.wasm"),
  ].filter(Boolean);
  const wasm = candidates.find((p) => existsSync(p));
  assert(wasm, "no built module: build the WebAssembly module first");

  const pairs = [];
  for (let i = 0; i < lines.length; i++) {
    if (!lines[i].startsWith("```js")) continue;
    const close = lines.findIndex((l, k) => k > i && l.startsWith("```"));
    const open2 = lines.findIndex((l, k) => k > close && l.startsWith("```"));
    if (lines.slice(close + 1, open2).join("").trim() !== "Output:" || lines[open2] !== "```text") continue;
    const close2 = lines.findIndex((l, k) => k > open2 && l.startsWith("```"));
    pairs.push({ code: lines.slice(i + 1, close), expected: lines.slice(open2 + 1, close2), at: i + 1 });
    i = close2;
  }
  assert(pairs.length >= 23, `only ${pairs.length} examples with output`);

  // A copy of the package files in a temporary folder, so the examples run as an installed package would.
  const dir = mkdtempSync(join(tmpdir(), "ricemath-cheb-readme-"));
  try {
    for (const name of ["cheb.js", "package.json"]) copyFileSync(join(js, name), join(dir, name));
    copyFileSync(wasm, join(dir, "cheb.wasm"));
    for (const { code, expected, at } of pairs) {
      const prelude = 'import { load } from "./cheb.js";\nconst cheb = await load();\n';
      writeFileSync(join(dir, "example.mjs"), prelude + code.join("\n") + "\n");
      const out = execFileSync(process.execPath, [join(dir, "example.mjs")], { encoding: "utf8" });
      assert.deepEqual(out.trimEnd().split("\n"), expected, `the example at line ${at}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
