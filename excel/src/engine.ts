import { ChebError, STATUS } from "../../wasm/js/cheb.js";
import type { Cheb } from "../../wasm/js/cheb.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
let current: Cheb | undefined;
let errorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);

export function setEngine(value: Cheb): void {
  current = value;
}
export function engine(): Cheb {
  if (!current) throw new Error("Excel engine is not set");
  return current;
}
export function setErrorFactory(factory: (code: ExcelErrorCode, message: string) => Error): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof ChebError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.EMPTY_SLICE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.message}`);
  }
}
