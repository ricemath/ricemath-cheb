// The npm package @ricemath/cheb: npm pack of wasm/js/, install of the tarball, load() with no argument.
// Run after wasm/build-npm.sh: node --test wasm/tests/package.mjs
// The recorded results: RICEMATH_CHEB_RESULTS, else target/wasm/fixture_results.tsv (made by the gate).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const js = fileURLToPath(new URL("../js/", import.meta.url));
const root = fileURLToPath(new URL("../../", import.meta.url));
const pkg = JSON.parse(readFileSync(join(js, "package.json"), "utf8"));
const results = process.env.RICEMATH_CHEB_RESULTS ?? join(root, "target/wasm/fixture_results.tsv");
const work = mkdtempSync(join(tmpdir(), "ricemath-cheb-npm-"));
const npm = (args, cwd) =>
  execFileSync("npm", args, { cwd, encoding: "utf8", env: { ...process.env, npm_config_update_notifier: "false" } });
/** @type {{ files: { path: string }[], filename: string }} */
let packed;
let installed;

before(() => {
  for (const name of ["cheb.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert(existsSync(join(js, name)), `wasm/js/${name} is missing: run wasm/build-npm.sh first`);
  }
  [packed] = JSON.parse(npm(["pack", "--json", "--pack-destination", work], js));
  const app = join(work, "app");
  mkdirSync(app);
  writeFileSync(join(app, "package.json"), JSON.stringify({ name: "probe", private: true, type: "module" }));
  npm(["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, packed.filename)], app);
  // A module inside the probe folder resolves the bare name through node_modules and the exports map.
  writeFileSync(join(app, "probe.mjs"), 'export * from "@ricemath/cheb";\n');
  installed = join(app, "node_modules/@ricemath/cheb");
});

after(() => rmSync(work, { recursive: true, force: true }));

test("package.json: public, version of Cargo.toml, files list", () => {
  assert(!Object.hasOwn(pkg, "private"));
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m);
  assert(cargo);
  assert.equal(pkg.version, cargo[1]);
  assert.equal(pkg.name, "@ricemath/cheb");
  assert.deepEqual(pkg.publishConfig, { access: "public" });
  assert.equal(pkg.engines.node, ">=22");
  assert.equal(pkg.repository.directory, "wasm/js");
  for (const name of ["cheb.wasm", "cheb.js", "cheb.d.ts", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert(pkg.files.includes(name), `files lists ${name}`);
  }
});

test("package.json: repository, homepage and bugs name the repository of Cargo.toml", () => {
  const cargoText = readFileSync(join(root, "Cargo.toml"), "utf8");
  const cargoRepo = cargoText.match(/^repository = "([^"]+)"/m);
  assert(cargoRepo, "Cargo.toml has no repository field");
  const repo = cargoRepo[1];
  assert.equal(pkg.repository?.url, `git+${repo}.git`, "field repository.url must be git+ the Cargo.toml repository + .git");
  assert.equal(pkg.repository.directory, "wasm/js", "field repository.directory must be wasm/js");
  assert(pkg.homepage?.startsWith(repo), `field homepage must start with ${repo}`);
  assert(pkg.bugs?.url?.startsWith(repo), `field bugs.url must start with ${repo}`);
  assert(Array.isArray(pkg.keywords) && pkg.keywords.includes("webassembly") && pkg.keywords.includes("wasm"), "field keywords must list webassembly and wasm");
  const cargoVersion = cargoText.match(/^version = "([^"]+)"/m);
  assert(cargoVersion, "Cargo.toml has no version field");
  assert.equal(pkg.version, cargoVersion[1], "field version must equal the Cargo.toml version");
});

test("tarball: no file of the packed tarball contains ricemath-cheb-rust", () => {
  for (const { path } of packed.files) {
    const text = readFileSync(join(js, path));
    assert(!text.includes("ricemath-cheb-rust"), `file ${path} of the tarball contains ricemath-cheb-rust`);
  }
});

test("tarball: holds the .wasm file and no file outside the files list", () => {
  const paths = packed.files.map((f) => f.path).sort();
  assert(paths.includes("cheb.wasm"));
  // npm always adds package.json.
  assert.deepEqual(paths, [...pkg.files, "package.json"].sort());
});

test("installed package: load() with no argument and load(bytes) give the recorded result", async () => {
  const cheb = await import(pathToFileURL(join(work, "app/probe.mjs")).href);
  const fromFile = await cheb.load();
  const fromBytes = await cheb.load(await readFile(join(installed, "cheb.wasm")));
  assert.equal(fromFile.version, fromBytes.version);
  for (const m of [fromFile, fromBytes]) {
    assert.equal(m.f64.evalSeriesF32([1, 2, 3], 0.5), 0.5);
    assert.equal(m.f64.evalSeriesRatio([1n, 2n, 3n], { num: 1n, den: 2n }), 0.5);
    assert.equal(m.f64.evalSeriesI64([1n, 2n, 3n], 0n), -2);
  }
  // The first f64 record with status 0 and a result, of a routine without a host function.
  const record = readFileSync(results, "utf8")
    .split("\n")
    .map((line) => line.split("\t"))
    .find((f) => f[0] === "R" && f[1] === "f64" && f[6] === "0" && f[7] !== "" && f[4] === "-");
  assert(record, `no usable record in ${results}`);
  const [, , name, , , encoded, , wanted] = record;
  const view = new DataView(new ArrayBuffer(8));
  const number = (s) => (view.setBigUint64(0, BigInt(`0x${s}`)), view.getFloat64(0));
  const bits = (x) => (view.setFloat64(0, x), view.getBigUint64(0).toString(16).padStart(16, "0"));
  const args = encoded === "" ? [] : encoded.split(",").map(number);
  for (const m of [fromFile, fromBytes]) {
    assert.deepEqual(Array.from(m.f64.call(name, args), bits), wanted.split(","), `${name} result bits`);
  }
});
