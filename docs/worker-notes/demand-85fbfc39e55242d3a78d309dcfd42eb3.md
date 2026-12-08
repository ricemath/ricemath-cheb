# Refactory 15 worker notes
- Plan: run golangci-lint (go, go/cgo) and ruff on the 10 listed files, fix each finding without changing arithmetic, shrink baselines if they list these files, run gate.
- fixed construct/calculus/eigen/docs_test/adaptive_test/calculus_test/roots_test/chebcgo-run/__init__.py; found sites by strict probe config (counts match task). Next: lint + tests; cgo dupImport is cgo-generated.
