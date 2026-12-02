I will add interval extrema for a Chebyshev series.
I will first prove that the new test fails on the base.
I will generate reference data from the permitted oracle definitions.
I will check the focused tests and the full gate.
The base test failed at the missing import. The routine now checks inputs and uses derivative roots.
The oracle uses mpmath and numpy. Sympy is absent and is not needed. I added replay and grid checks for both types.
Both focused tests pass. The T_n identity check uses the unit interval; mapped replay uses its stated 64 eps value bound.
