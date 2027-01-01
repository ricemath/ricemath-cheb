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
  "# @ricemath/cheb, for JavaScript and TypeScript",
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
  const found = headings().filter((h) => h.startsWith("# ") || h.startsWith("## "));
  assert.deepEqual(found, SECTIONS);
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

/** Every js block that a text block follows: [code, expected output]. */
function examples() {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== "```js") continue;
    const close = lines.indexOf("```", i + 1);
    let j = close + 1;
    while (lines[j] === "") j++;
    if (lines[j] !== "```text") continue;
    const end = lines.indexOf("```", j + 1);
    out.push([lines.slice(i + 1, close).join("\n"), lines.slice(j + 1, end).join("\n")]);
    i = end;
  }
  return out;
}

test("each example runs and prints the text block after it", () => {
  const blocks = examples();
  assert(blocks.length >= 36, `found ${blocks.length} examples`);
  const candidates = [
    process.env.RICEMATH_CHEB_WASM,
    join(root, "target/wasm/ricemath_cheb_wasm.wasm"),
    join(js, "cheb.wasm"),
  ].filter(Boolean);
  const wasm = candidates.find((p) => existsSync(p));
  assert(wasm, "no built module: build the WebAssembly module first");
  // A copy of the package files in a temporary folder, so the examples run as an installed package would.
  const dir = mkdtempSync(join(tmpdir(), "ricemath-cheb-readme-"));
  try {
    for (const name of ["cheb.js", "number-forms.js", "number-inputs.js", "package.json"]) copyFileSync(join(js, name), join(dir, name));
    copyFileSync(wasm, join(dir, "cheb.wasm"));
    const prelude = 'import { load, ChebError } from "./cheb.js";\nconst cheb = await load();\n';
    blocks.forEach(([code, expected], k) => {
      const source = code.includes("import ")
        ? code.replace('from "@ricemath/cheb"', 'from "./cheb.js"')
        : prelude + code;
      writeFileSync(join(dir, `example${k}.mjs`), source + "\n");
      const out = execFileSync(process.execPath, [join(dir, `example${k}.mjs`)], { encoding: "utf8" });
      assert.equal(out.trimEnd(), expected, `example ${k}: ${code.split("\n")[0]}`);
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("each function of the type file has its own section", () => {
  const dts = readFileSync(join(js, "cheb.d.ts"), "utf8");
  const names = [...dts.matchAll(/^  (\w+)\(/gm)].map((m) => m[1]).filter((n) => n !== "call" && n !== "testFunction" && n !== "constructor");
  // Number forms share the Number types section and the plain function section.
  const missing = names.filter((n) => {
    const form = /^(.*)(F32|Ratio|I64)$/.exec(n);
    return form
      ? !names.includes(form[1]) || !readme.includes(`\`\`${form[2]}\`\``.replace(/``/g, "`"))
      : !readme.includes(`### \`${n}\``);
  });
  assert.deepEqual(missing, []);
});
