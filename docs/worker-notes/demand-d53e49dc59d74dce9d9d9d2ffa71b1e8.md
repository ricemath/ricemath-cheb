Will add native fixture records and Node replay and type checks within the task file set.
Will prove callback fixtures, type drift detection, and wasm-only result drift detection.
Will run the project gate and record results and timing here for the launcher commit.
Node 22 and the wasm target are installed. Read the ABI and C replay mapping; next write the three checks.
Wrote native output, Node checks, and the gate step. The first types check failed because no module was built. Added empty and NaN left-series probes so a swapped series_add reports a different error input.
