package cheb

// clenshaw sums sum(coeffs[k]*T_k(x)) by b_k = c_k + 2*x*b_(k+1) - b_(k+2).
func clenshaw[T Float](coeffs []T, x T) T {
	var b1, b2 T
	if len(coeffs) == 0 {
		return 0
	}
	for k := len(coeffs) - 1; k >= 1; k-- {
		b0 := T(T(coeffs[k]+T(T(2*x)*b1)) - b2)
		b2, b1 = b1, b0
	}
	return T(T(coeffs[0]+T(x*b1)) - b2)
}

// EvalSeries returns p(x) = sum(coeffs[k]*T_k(x)) by the Clenshaw recurrence
// b_k = c_k + 2*x*b_(k+1) - b_(k+2), p = c_0 + x*b_1 - b_2. x is dimensionless on [-1, 1].
// The result has the unit of the coefficients.
// Errors: EmptySliceError, TooLargeError or InvalidInputError for coeffs, then InvalidInputError for x.
func EvalSeries[T Float](coeffs []T, x T) (T, error) {
	if err := checkValues("coeffs", coeffs); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	return notNaN("coeffs", clenshaw(coeffs, x))
}

// EvalSeriesOn returns p(t) = sum(coeffs[k]*T_k(x)) with x = (t-mid)/half, t in interval units.
// The result has the unit of the coefficients.
// Errors: EmptySliceError, TooLargeError or InvalidInputError for coeffs, then InvalidInputError for t.
func EvalSeriesOn[T Float](interval Interval[T], coeffs []T, t T) (T, error) {
	if err := checkValues("coeffs", coeffs); err != nil {
		return 0, err
	}
	if err := checkFinite("t", t); err != nil {
		return 0, err
	}
	return notNaN("coeffs", clenshaw(coeffs, interval.ToUnit(t)))
}
