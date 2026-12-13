// The C page docs/c-api.md: each c block that "Output:" and a text block follow is compiled, run, and its output
// must equal the text block. A block that does not start with #include sits inside main.
// Run after the C library build: node --test capi/tests/page_examples.mjs
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const lines = readFileSync(join(root, "docs/c-api.md"), "utf8").split("\n");
const PRE = '#include <stdio.h>\n#include "ricemath_cheb.h"\n\nint main(void)\n{\n';

test("each C example of the page compiles, runs and prints the output that the page shows", () => {
  const pairs = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== "```c") continue;
    const close = lines.findIndex((l, k) => k > i && l.startsWith("```"));
    const open2 = lines.findIndex((l, k) => k > close && l.startsWith("```"));
    if (lines.slice(close + 1, open2).join("").trim() !== "Output:" || lines[open2] !== "```text") continue;
    const close2 = lines.findIndex((l, k) => k > open2 && l.startsWith("```"));
    pairs.push({ code: lines.slice(i + 1, close), expected: lines.slice(open2 + 1, close2), at: i + 1 });
    i = close2;
  }
  assert(pairs.length >= 23, `only ${pairs.length} examples with output`);
  const dir = mkdtempSync(join(tmpdir(), "ricemath-cheb-c-page-"));
  try {
    for (const { code, expected, at } of pairs) {
      const text = code.join("\n");
      const source = text.startsWith("#include")
        ? text + "\n"
        : PRE + code.map((l) => (l ? "    " + l : l)).join("\n") + "\n    return 0;\n}\n";
      writeFileSync(join(dir, "ex.c"), source);
      execFileSync("cc", ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", join(root, "capi/include"),
        join(dir, "ex.c"), join(root, "target/release/libricemath_cheb_capi.a"), "-ldl", "-lpthread", "-lm", "-o", join(dir, "ex")]);
      const out = execFileSync(join(dir, "ex"), { encoding: "utf8" });
      assert.deepEqual(out.trimEnd().split("\n"), expected, `the example at line ${at}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
