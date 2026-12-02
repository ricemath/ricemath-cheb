Read the project rules and inspect the extrema generator.
Fix the reported import and precision findings with a small change.
Run the focused Rust test and the project gate.
Reproduced both findings. Use the existing runtime import pattern and a 60-digit precision context.
Focused Rust tests pass. Ruff required explicit endpoint types after the runtime import change; added Any for mpmath values.
Ruff rejects Any. Keep the integer interval endpoints as integers in the oracle signature. Check byte-identical generation again.
Pyright, Vulture and Ruff pass. Both regenerated data files match their original bytes. Run the gate after generation ends.
Done: both reported findings are fixed. Pyright, Vulture, Ruff, extrema tests and tools/gate.sh pass; the gate ends GATE GREEN. Generated data is byte-identical.
