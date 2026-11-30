# Changelog

## Unreleased

- Repository seeded from the ricemath-orthopoly seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, `MAX_LEN`, `MAX_ORDER`, `Interval` and the
  input checks.
- Chebyshev points of the first and second kind, the four transforms (values to coefficients and back) and
  Clenshaw evaluation on `[-1, 1]` and on an interval, with unit tests and the replay of every fixture row
  (f64 and f32).
- Stub modules and specs for the other 13 routines; fixtures for all of them with an mpmath oracle, a second
  calculation in sympy or closed forms, and numpy values; fixture and spec checks in the gate.
