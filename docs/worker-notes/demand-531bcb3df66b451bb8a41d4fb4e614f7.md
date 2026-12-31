Plan: add docs/pages/examples.md (3-6 worked examples, Rust+Python, printed results), check via existing doc example checker, README link, changelog. Next: read AGENTS.md, doc checkers.
Min 2: examples = beam total load (definite_integral), flow from 3 readings (eval_series_on), roots of offset. Rust tests in new tests/worked_examples.rs; test body = page block; checker asserts text block literal in body. Python not run (pyrmathcheb not installed) - report.
Min ~12: page, tests, changelog, README done; running fmt/clippy/test then commit.
Last: tests pass (worked_examples 4, doc_examples 10), fmt ok, clippy ok. Gate not run (budget). Python blocks not executed.
