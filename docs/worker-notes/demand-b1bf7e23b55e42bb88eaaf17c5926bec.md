# Worker notes: CHEB-REFACTORY-16

Plan: run ruff (tools/lint/ruff.toml) on the 5 Python files and golangci-lint/go vet on the 5 Go test files,
fix each finding without changing behaviour, then shrink the baselines if they list these files.
Baselines at start: tools/lint/baseline.txt and ruff-baseline.toml list none of the 10 files.
