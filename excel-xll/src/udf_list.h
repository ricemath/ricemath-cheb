/* C function, Excel id, call shape, help with units. */
UDF(series_add, SERIES_ADD, binary, "Adds two series on the same interval. Chebyshev coefficients in the input units.")
UDF(series_multiply, SERIES_MULTIPLY, binary, "Multiplies two series on the same interval and truncates to out coefficients. Coefficients in the product of the input units.")
UDF(series_multiply_x, SERIES_MULTIPLY_X, unary, "Multiplies a series by the unit coordinate x = to_unit(t). Coefficients in the input units, with no interval scale.")
UDF(series_from_monomial, SERIES_FROM_MONOMIAL, unary, "Converts ascending powers of x = to_unit(t) to Chebyshev coefficients. Coefficients in the input units.")
