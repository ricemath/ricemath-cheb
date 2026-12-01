import { readFileSync } from "node:fs";
import { ChebError, load } from "./cheb.js";

const m = await load(readFileSync(process.argv[2]));
const coeffs = m.f64.fromFnAdaptive(m.testFunction("exp", "f64"), 0, 1, 1e-14, 65);
console.log(`adaptive: ${coeffs.length}`);
console.log(`value: ${m.f64.evalSeriesOn(0, 1, coeffs, 0.5).toPrecision(17)}`);
console.log(`integral: ${m.f64.definiteIntegral(0, 1, coeffs).toPrecision(17)}`);
console.log(`roots: ${Array.from(m.f64.roots(-1, 1, [-0.5, 0, 1]),
  (x) => x.toPrecision(17)).join(" ")}`);
console.log(`points: ${Array.from(m.f32.chebyshevPointsSecond(5),
  (x) => x.toPrecision(9)).join(" ")}`);
console.log(`callback: ${Array.from(m.f64.fromFn(t => 2 * t - 1, 0, 1, 2)).join(" ")}`);
try {
  m.f64.evalSeries([], 0.3);
} catch (error) {
  if (!(error instanceof ChebError)) throw error;
  console.log(`error: ${error.status} ${error.code} ${error.input}`);
}
