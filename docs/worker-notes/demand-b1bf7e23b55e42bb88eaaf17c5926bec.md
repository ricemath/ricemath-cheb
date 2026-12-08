# Worker notes: CHEB-REFACTORY-16

Plan: run ruff (tools/lint/ruff.toml) on the 5 Python files and golangci-lint/go vet on the 5 Go test files,
fix each finding without changing behaviour, then shrink the baselines if they list these files.
Baselines at start: tools/lint/baseline.txt and ruff-baseline.toml list none of the 10 files.
- ruff: fixed I001 x3 (ruff --fix --select I001), E501 (split regex to a variable), S603 (subprocess options dict, same form as check_lints.py). ruff now clean.
- Go: the go binary in ~/.local/go/bin needs approval here, so golangci-lint could not run. Fixed by reading:
  clenshaw_test blank error from NewInterval (errcheck), eigen_test err shadow, interval_test closure err shadow.
- Not found by reading: chebcgo_test govet site, construct_test gocritic site. Needs a golangci-lint run to confirm.
