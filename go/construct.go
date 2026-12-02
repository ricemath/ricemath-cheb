package cheb

// FromFn writes the coefficients of the degree len(coeffs)-1 interpolant of f on
// interval, sampled at the mapped second-kind points into work[:n], then
// transformed by ValuesToCoeffs. f takes interval units; coefficients have the
// units of f. Errors, in order: EmptySliceError or TooLargeError (coeffs);
// SliceTooShortError (work, needed n); InvalidInputError (f) for a nonfinite
// sample, before any change to coeffs.
func FromFn[T Float](f func(T) T, interval Interval[T], coeffs, work []T) error {
	if err := checkSlice("coeffs", len(coeffs)); err != nil {
		return err
	}
	n := len(coeffs)
	if err := checkMinLen("work", len(work), n); err != nil {
		return err
	}
	samples := work[:n]
	for j := range samples {
		samples[j] = f(interval.FromUnit(pointSecond[T](j, n)))
		if err := checkFinite("f", samples[j]); err != nil {
			return err
		}
	}
	return ValuesToCoeffs(samples, coeffs)
}

func prepare[T Float](a, b, coeffs, work []T) (samples, points []T, err error) {
	if err = checkValues("a", a); err != nil {
		return nil, nil, err
	}
	if err = checkValues("b", b); err != nil {
		return nil, nil, err
	}
	if err = checkSlice("coeffs", len(coeffs)); err != nil {
		return nil, nil, err
	}
	n := len(coeffs)
	if err = checkMinLen("work", len(work), 2*n); err != nil {
		return nil, nil, err
	}
	samples, points = work[:n], work[n:2*n]
	return samples, points, ChebyshevPointsSecond(points)
}

// SeriesQuotient writes the n = len(coeffs) coefficients of the interpolant of
// a/b on [-1, 1]; a and b are Chebyshev series in a dimensionless coordinate.
// work[:2n] holds the samples and the points. Errors, in order: checks of a, b,
// coeffs (EmptySliceError, TooLargeError, InvalidInputError), SliceTooShortError
// (work, needed 2n), InvalidInputError (b) if b is zero or a quotient is not finite.
func SeriesQuotient[T Float](a, b, coeffs, work []T) error {
	samples, points, err := prepare(a, b, coeffs, work)
	if err != nil {
		return err
	}
	for i, x := range points {
		d, err := EvalSeries(b, x)
		if err != nil {
			return err
		}
		num, err := EvalSeries(a, x)
		if err != nil {
			return err
		}
		q := num / d
		if d == 0 || !isFinite(q) {
			return &InvalidInputError{Name: "b", Reason: "b is zero or the quotient is not finite"}
		}
		samples[i] = q
	}
	return ValuesToCoeffs(samples, coeffs)
}

// SeriesCompose writes the n = len(coeffs) coefficients of the interpolant of
// f(g(x)) on [-1, 1]; f and g are Chebyshev series and g must stay in [-1, 1].
// work[:2n] holds the samples and the points. Errors, in order: checks of f, g,
// coeffs (EmptySliceError, TooLargeError, InvalidInputError), SliceTooShortError
// (work, needed 2n), InvalidInputError (g) if g leaves [-1, 1] or is not finite.
func SeriesCompose[T Float](f, g, coeffs, work []T) error {
	samples, points, err := prepare(f, g, coeffs, work)
	if err != nil {
		return err
	}
	for i, x := range points {
		y, err := EvalSeries(g, x)
		if err != nil {
			return err
		}
		if abs(y) > 1 || !isFinite(y) {
			return &InvalidInputError{Name: "g", Reason: "g is outside [-1, 1]"}
		}
		if samples[i], err = EvalSeries(f, y); err != nil {
			return err
		}
	}
	return ValuesToCoeffs(samples, coeffs)
}
