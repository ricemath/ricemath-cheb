Will add native fixture records and Node replay and type checks within the task file set.
Will prove callback fixtures, type drift detection, and wasm-only result drift detection.
Will run the project gate and record results and timing here for the launcher commit.
Node 22 and the wasm target are installed. Read the ABI and C replay mapping; next write the three checks.
Wrote native output, Node checks, and the gate step. The first types check failed because no module was built. Added empty and NaN left-series probes so a swapped series_add reports a different error input.
Types check passed (3 exports, 6 declarations, 29 members). Removing roots made it exit 1; restored declarations. Clippy found a partial-order comparison; replaced it with a finite check and direct bound comparison.
Matched the C replay point-set deduplication to avoid repeated vector calls for each point entry. All unique point sets and all other fixture rows remain covered; next run replay and inject the wasm-only fault.
Replay passed 4163 calls (2083 f64, 2080 f32) and 17 wrapper checks in 0.31 seconds. Swapped wasm-only series_add inputs: replay exited 1 and named series_add; restored Rust source.
Commit evidence: missing roots exits 1; wasm-only swapped series_add exits 1 with 24 differences naming series_add. Both edits were restored. Added gate step took 4.590 seconds with warm builds. Both missing-tool branches print SKIPPED and end GATE GREEN. Full gate is running.
Complete: tools/gate.sh exited 0 and ended GATE GREEN. Formatting, workspace clippy/tests/docs, no_std checks, C checks, and wasm checks passed. Three new task files plus the required worker notes; no dependencies or fixtures changed. The launcher owns the commit.
