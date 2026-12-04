import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
const prefix =
  process.env.RICEMATH_JS_TOOLS ?? resolve(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(resolve(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const config = ts.readConfigFile(
  new URL("./tsconfig.json", import.meta.url).pathname,
  ts.sys.readFile,
);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, import.meta.dirname);
const program = ts.createProgram(
  [...parsed.fileNames, ...ts.sys.readDirectory(resolve(import.meta.dirname, "tests"), [".ts"])],
  {
    ...parsed.options,
    types: ["node"],
    typeRoots: [resolve(prefix, "node_modules/@types")],
  },
);
export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program] } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
