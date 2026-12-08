# This project has no pytest. python/tests/test_pyo3_errors.py (run by tools/gate.sh) proves each
# scenario of this file; the test function is named after each scenario.
Feature: pyo3 error classes and error mapping

  # test_classes_match
  Scenario: pyo3 error classes match the ctypes error classes
    Given the built module pyrmathcheb._native_pyo3
    When each exception class of python/pyrmathcheb/_errors.py is looked up in it
    Then a class with the same name, the same base chain, the same fields and the same status number exists

  # test_status_mapping
  Scenario: pyo3 maps each status to the ctypes error class
    Given each C status that the ctypes layer maps to an error class
    When the pyo3 error mapping receives the Rust error for that status
    Then it raises the same class with the same message

  # test_unknown_status
  Scenario: pyo3 maps an unknown status to the fallback class
    Given a status number that the ctypes layer does not know
    When the pyo3 error mapping receives it
    Then it raises the same fallback class that the ctypes layer raises for an unknown status
