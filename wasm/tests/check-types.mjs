import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as js from "../js/cheb.js";

try {
  const source = await readFile(new URL("../js/cheb.js", import.meta.url), "utf8");
  const types = await readFile(new URL("../js/cheb.d.ts", import.meta.url), "utf8");
  const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
  assert(!/^export\s+(?:\{|default\b)/m.test(source), "unsupported export form");
  const exports = names(source, /^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm);
  assert.deepEqual(exports, Object.keys(js).sort(), "JavaScript exports");
  const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  assert.deepEqual(declarations.filter(m => !["interface", "type"].includes(m[1])).map(m => m[2]).sort(), exports, "value declarations");
  const members = name => {
    const body = types.match(new RegExp(`^export interface ${name} \{([\\s\\S]*?)^\}`, "m"));
    assert(body, `missing interface ${name}`);
    // overloads (plain and stdDev forms) repeat a member name: count each name once
    return [...new Set(names(body[1], /^\s+([A-Za-z_$][\w$]*)\s*[( :]/gm))];
  };
  const m = await js.load(await readFile(process.argv[2]));
  for (const type of ["f64", "f32"]) assert.deepEqual(members("Functions"), Object.keys(m[type]).sort(), `${type} Functions members`);
  assert.deepEqual(members("Cheb"), Object.keys(m).sort(), "Cheb members");
  const pkg = JSON.parse(await readFile(new URL("../js/package.json", import.meta.url), "utf8"));
  assert(!Object.hasOwn(pkg, "private"));
  assert.equal(pkg.name, "@ricemath/cheb");
  assert.equal(pkg.type, "module");
  assert(!Object.hasOwn(pkg, "dependencies"));
  console.log(`types check: ${exports.length} exports, ${declarations.length} declarations, ${members("Functions").length + members("Cheb").length} members match`);
} catch (error) {
  console.error(error);
  process.exitCode = 1;
}
