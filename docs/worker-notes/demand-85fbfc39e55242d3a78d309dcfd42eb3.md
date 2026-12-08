# Refactory 15 worker notes
- Plan: run golangci-lint (go, go/cgo) and ruff on the 10 listed files, fix each finding without changing arithmetic, shrink baselines if they list these files, run gate.
- fixed construct/calculus/eigen/docs_test/adaptive_test/calculus_test/roots_test/chebcgo-run/__init__.py; found sites by strict probe config (counts match task). Next: lint + tests; cgo dupImport is cgo-generated.
- 2026-12-08T19:09:40Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-85fbfc39e55242d3a78d309dcfd42eb3.md, go/adaptive_test.go, go/calculus.go, go/calculus_test.go, go/cgo/chebcgo.go, go/construct.go, go/docs_test.go, go/eigen.go, go/roots_test.go, python/pyrmathcheb/__init__.py.
