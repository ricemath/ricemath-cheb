# This project has no pytest. The step "Python: pyo3 package (python/pyo3)" of tools/gate.sh proves
# each scenario of this file.
Feature: pyo3 package python/pyo3

  Scenario: pyo3 package builds outside the root workspace
    Given the head
    When cargo build --manifest-path python/pyo3/Cargo.toml runs
    Then it exits 0
    And cargo metadata of the root workspace does not list the package pyrmathcheb-pyo3

  Scenario: pyo3 package passes the root lints
    Given the pyo3 package with the lint tables copied from the root Cargo.toml
    When cargo clippy runs on it with -D warnings
    Then it reports no warnings

  Scenario: gate runs the pyo3 step
    Given the head
    When tools/gate.sh runs
    Then its pyo3 step runs python/tests/test_pyo3_errors.py with a limit of 60 seconds
    And the last line is GATE GREEN
