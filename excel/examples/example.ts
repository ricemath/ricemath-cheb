import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/cheb.js";
import { setEngine } from "../src/engine.ts";
import {
  chebyshev_points_second,
  definite_integral,
  eval_series,
  roots,
  series_add,
  series_from_monomial,
  series_multiply,
} from "../src/functions.ts";

function trimFixed(text: string): string {
  const dot = text.indexOf(".");
  if (dot < 0) return text;
  let end = text.length;
  while (end > dot + 1 && text.charAt(end - 1) === "0") end -= 1;
  if (text.charAt(end - 1) === ".") end -= 1;
  return text.slice(0, end);
}

function exponentOf(abs: number): number {
  const guess = Math.floor(Math.log10(abs));
  const base = 10 ** guess;
  if (abs < base) return guess - 1;
  if (abs >= base * 10) return guess + 1;
  return guess;
}

function rounded(abs: number, exponent: number, scientific: boolean): string {
  const scaled = scientific ? abs / 10 ** exponent : abs;
  const places = scientific ? 11 : 11 - exponent;
  return scaled.toFixed(places);
}

/** Twelve significant digits, trailing zeros omitted, as C printf "%.12g". */
export function digits(value: number): string {
  if (!Number.isFinite(value)) return String(value);
  const sign = value < 0 || Object.is(value, -0) ? "-" : "";
  const abs = Math.abs(value);
  if (abs === 0) return `${sign}0`;
  let exponent = exponentOf(abs);
  let scientific = exponent < -4 || exponent >= 12;
  let body = rounded(abs, exponent, scientific);
  if (Number(body) >= 10) {
    exponent += 1;
    scientific = exponent < -4 || exponent >= 12;
    body = rounded(abs, exponent, scientific);
  }
  const shown = trimFixed(body);
  if (!scientific) return sign + shown;
  const exp = String(Math.abs(exponent)).padStart(2, "0");
  return `${sign}${shown}e${exponent < 0 ? "-" : "+"}${exp}`;
}

function cells(value: number | number[][]): string {
  const flat = typeof value === "number" ? [value] : value.flat();
  return flat.map((item: number): string => digits(item)).join(" ");
}

function cell(formula: string, run: () => number | number[][]): string {
  try {
    return `${formula} = ${cells(run())}`;
  } catch (error: unknown) {
    const message = error instanceof Error ? error.message : "unknown error";
    return `${formula} = ${message}`;
  }
}

/** Prints formulas as an Excel user sees them: values, then two error cells. */
export function report(): string {
  const lines = [
    cell("=CHEB.CHEBYSHEV_POINTS_SECOND(3)", (): number[][] => chebyshev_points_second(3)),
    cell("=CHEB.EVAL_SERIES({1.5,2,0.5},0.5)", (): number => eval_series([[1.5, 2, 0.5]], 0.5)),
    cell("=CHEB.DEFINITE_INTEGRAL({0,2},{1.5,2,0.5})", (): number =>
      definite_integral(
        [
          [0, 2],
        ],
        [[1.5, 2, 0.5]],
      ),
    ),
    cell("=CHEB.SERIES_FROM_MONOMIAL({1,2,3},3)", (): number[][] =>
      series_from_monomial([[1, 2, 3]], 3),
    ),
    cell("=CHEB.ROOTS({-1,1},{-0.5,0,1})", (): number[][] => roots([[-1, 1]], [[-0.5, 0, 1]])),
    cell("=CHEB.SERIES_MULTIPLY({1},{1},0)", (): number[][] => series_multiply([[1]], [[1]], 0)),
    cell("=CHEB.SERIES_ADD({1},{1},2)", (): number[][] => series_add([[1]], [[1]], 2)),
  ];
  return `${lines.join("\n")}\n`;
}

function isScript(): boolean {
  const entry = process.argv[1];
  return entry !== undefined && resolve(entry) === fileURLToPath(import.meta.url);
}

if (isScript()) {
  const wasm = process.argv[2];
  if (wasm === undefined) throw new Error("Pass the wasm module path");
  setEngine(await load(readFileSync(wasm)));
  process.stdout.write(report());
}
