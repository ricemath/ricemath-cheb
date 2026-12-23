import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { spawnSync } from "node:child_process";
const root = resolve(import.meta.dirname, "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  if (!/^number(?:\[\]\[\])?$/.test(type)) fail(`Unsupported type ${type}`);
  return { type: "number", dimensionality: type.endsWith("[][]") ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    for (const match of read(`excel/src/${file}`).matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([\s\S]*?)\):\s*(number(?:\[\]\[\])?(?: \| number\[\]\[\])?)\s*\{/g,
    )) {
      const [, block, , signature, result] = match;
      const lines = block.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const firstTag = lines.findIndex((line) => line.startsWith("@"));
      const description = lines.slice(0, firstTag).join(" ").trim();
      if (!description) fail(`${id}: missing description`);
      for (const line of lines.filter((line) => line.startsWith("@param"))) {
        if (!/^@param \w+\s+\S/.test(line)) fail(`${id}: missing @param text`);
      }
      const parameters = signature
        .split(",")
        .map((part) => part.trim())
        .filter(Boolean)
        .map((part) => {
          const parsed = /^(\w+)(\?)?:\s*(number(?:\[\]\[\])?)$/.exec(part);
          if (!parsed) fail(`${id}: unsupported parameter ${part}`);
          const [, name, optional, type] = parsed;
          const text = lines
            .find((line) => new RegExp(`^@param ${name}(?:\\s|$)`).test(line))
            ?.slice(7 + name.length)
            .trim();
          if (!text) fail(`${id}: missing @param ${name} text`);
          return {
            name,
            description: text,
            ...shape(type),
            ...(optional ? { optional: true } : {}),
          };
        });
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: shape(result.includes("|") ? "number[][]" : result),
      });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions: functions.sort((a, b) => a.id.localeCompare(b.id)) };
}
function functionsJson(check) {
  const data = metadata();
  const text = `${JSON.stringify(data, null, 2)}\n`;
  const path = "excel/generated/functions.json";
  if (check) {
    const actual = existsSync(resolve(root, path)) ? read(path).split("\n") : [];
    const expected = text.split("\n");
    const line = expected.findIndex((value, i) => value !== actual[i]);
    if (line >= 0 || actual.length !== expected.length) {
      const index = line >= 0 ? line : expected.length;
      const id = [...expected.slice(0, index + 1)]
        .reverse()
        .find((value) => value.includes('"id"'));
      fail(`${id?.trim() ?? data.functions[0].id}: differs at line ${index + 1}`);
    }
  } else {
    mkdirSync(dirname(resolve(root, path)), { recursive: true });
    writeFileSync(resolve(root, path), text);
  }
}
// Parse the small XML subset used by this manifest. Reject declarations with entities.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  let roots = 0;
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml || /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(xml))
    fail("Malformed XML token");
  for (const token of tokens) {
    if (token.startsWith("<!--")) {
      if (token.slice(4, -3).includes("--")) fail("Malformed XML comment");
      continue;
    }
    if (token.startsWith("<?")) {
      if (token !== tokens[0] || token !== '<?xml version="1.0" encoding="UTF-8"?>')
        fail("Malformed XML declaration");
      continue;
    }
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("Malformed XML text");
      continue;
    }
    if (token.startsWith("</")) {
      if (token !== `</${stack.pop()}>`) fail("Malformed XML closing tag");
      continue;
    }
    const tag =
      /^<([A-Za-z_][\w:.-]*)((?:\s+[A-Za-z_][\w:.-]*\s*=\s*(?:"[^"<>]*"|\x27[^\x27<>]*\x27))*)\s*\/?>$/.exec(
        token,
      );
    if (!tag) fail("Malformed XML tag");
    const attrs = {};
    for (const [, key, , value] of tag[2].matchAll(/([A-Za-z_][\w:.-]*)\s*=\s*(["\x27])(.*?)\2/g)) {
      if (Object.hasOwn(attrs, key)) fail("Duplicate XML attribute");
      attrs[key] = value;
    }
    if (!stack.length && ++roots !== 1) fail("Multiple XML roots");
    elements.push({ name: tag[1], attrs });
    if (!token.endsWith("/>")) stack.push(tag[1]);
  }
  if (stack.length || roots !== 1 || elements[0].name !== "OfficeApp")
    fail("Malformed XML document");
  return elements;
}
function manifest() {
  const xml = read("excel/manifest.xml"),
    elements = xmlElements(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("Invalid manifest GUID");
  if (!xml.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Invalid manifest Version");
  const namespace = elements.find((e) => e.name === "Namespace")?.attrs.resid;
  if (
    !namespace ||
    !elements.some((e) => e.attrs.id === namespace && e.attrs.DefaultValue === "CHEB")
  )
    fail("Invalid CHEB namespace");
  const files = new Map([
    ["excel/src/functions.html", "excel/src/functions.html"],
    ["excel/generated/functions.json", "excel/generated/functions.json"],
    ...readdirSync(resolve(root, "excel/src"))
      .filter((f) => f.endsWith(".ts"))
      .map((f) => [`excel/src/${f.replace(/\.ts$/, ".js")}`, `excel/src/${f}`]),
  ]);
  const urls = elements.filter(
    (e) => e.name === "bt:Url" || (e.name === "SourceLocation" && e.attrs.DefaultValue),
  );
  if (!urls.length) fail("Manifest has no resource URLs");
  for (const e of urls) {
    const url = new URL(e.attrs.DefaultValue);
    const source = files.get(url.pathname.slice(1));
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !source ||
      !existsSync(resolve(root, source))
    )
      fail(`Missing manifest resource: ${url.href}`);
  }
  for (const e of elements.filter((item) => item.attrs.resid)) {
    if (!elements.some((resource) => resource.attrs.id === e.attrs.resid))
      fail(`Missing resource id: ${e.attrs.resid}`);
  }
}
function build(out) {
  if (!out) fail("Usage: build <out>");
  manifest();
  functionsJson(true);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", resolve(out)],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("tsc failed");
  for (const file of [
    "wasm/js/cheb.js",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    const destination = resolve(out, file);
    mkdirSync(dirname(destination), { recursive: true });
    cpSync(resolve(root, file), destination);
  }
  const wasm = resolve(root, "target/wasm/ricemath_cheb_wasm.wasm");
  if (existsSync(wasm)) cpSync(wasm, resolve(out, "excel/src/ricemath_cheb_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) manifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
