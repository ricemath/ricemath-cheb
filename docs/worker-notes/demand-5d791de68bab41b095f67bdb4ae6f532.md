Read the project rules and inspect the extrema generator.
Fix the reported import and precision findings with a small change.
Run the focused Rust test and the project gate.
Reproduced both findings. Use the existing runtime import pattern and a 60-digit precision context.
Focused Rust tests pass. Ruff required explicit endpoint types after the runtime import change; added Any for mpmath values.
