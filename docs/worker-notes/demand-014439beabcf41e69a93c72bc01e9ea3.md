CHEB-LINT-CLEAR-ALL: remove lint exceptions listed in tools/lint/baseline.txt by fixing code, lower baseline lines. First: read baseline and checker.
All 5 Rust exceptions are needed (267 findings without them, via examples/validation_report.rs). Keep with specific reasons; checker now rejects the placeholder. harness.c NOLINT already has a reason. Next: gate.
