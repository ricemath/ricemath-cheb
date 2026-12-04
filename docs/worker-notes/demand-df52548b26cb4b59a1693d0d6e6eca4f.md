# CHEB-EXCEL-4 document, example, README

The add-in already exposes 32 custom functions. This row only documents them.

I will add `excel/examples/example.ts` (load wasm, setEngine, print four or five `=CHEB.<ID>` formulas from different modules plus `#NUM!` and `#VALUE!`), `docs/excel.md` in the style of `docs/wasm.md`, `excel/tests/docs.test.ts` to lock the example output, the source block, and every `functions.json` id, and one README bullet.

No other files. Then run the Excel test and `tools/gate.sh`.
