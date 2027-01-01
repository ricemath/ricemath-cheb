/** Checked input conversions for the generated number forms. */

/** @param {number} value @returns {number} */
export function floatInput(value) {
  if (typeof value !== "number") throw new TypeError("expected a number");
  const rounded = Math.fround(value);
  if (!Number.isFinite(rounded)) throw new RangeError("value is outside finite f32");
  return rounded;
}

/** @param {bigint} value @returns {number} */
export function integerInput(value) {
  if (typeof value !== "bigint") throw new TypeError("expected a bigint");
  if (value < -(2n ** 63n) || value >= 2n ** 63n) throw new RangeError("value is outside signed i64");
  if (value < -BigInt(Number.MAX_SAFE_INTEGER) || value > BigInt(Number.MAX_SAFE_INTEGER)) {
    throw new RangeError("integer cannot enter a rounded number form without loss");
  }
  return Number(value);
}

/** @param {import("./cheb.d.ts").RatioInput} value @returns {number} */
export function ratioInput(value) {
  if (typeof value === "bigint") return integerInput(value);
  if (value === null || typeof value !== "object") throw new TypeError("expected a bigint or ratio");
  const num = integerInput(value.num);
  const den = integerInput(value.den);
  if (den === 0) throw new RangeError("ratio denominator is zero");
  return num / den;
}

/** @param {ArrayLike<number>} values @returns {number[]} */
export function floatList(values) {
  return Array.from(values, floatInput);
}

/** @param {ArrayLike<bigint>} values @returns {number[]} */
export function integerList(values) {
  return Array.from(values, integerInput);
}

/** @param {ArrayLike<import("./cheb.d.ts").RatioInput>} values @returns {number[]} */
export function ratioList(values) {
  return Array.from(values, ratioInput);
}

/** @param {number | ArrayLike<number>} value @returns {number | number[]} */
export function floatStd(value) {
  return typeof value === "number" ? floatInput(value) : floatList(value);
}
