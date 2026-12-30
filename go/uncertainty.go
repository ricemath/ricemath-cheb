package cheb

// Uncertainty (_u) forms. stdDev has one entry for all samples or one entry for each sample;
// each entry is finite and not negative. The errors of two samples are independent. For a
// linear map the variances are exact: var(y_k) = sum over j of (A_kj stdDev_j)^2. The value
// part has the same bits as the function without uncertainty.

func checkStd[T Float](stdDev []T, n int) error {
	if len(stdDev) != 1 {
		if err := checkLen("std_dev", len(stdDev), n); err != nil {
			return err
		}
	}
	for _, s := range stdDev {
		if !isFinite(s) || s < 0 {
			return &InvalidInputError{Name: "std_dev", Reason: "every std_dev must be finite and not negative"}
		}
	}
	return nil
}

func stdAt[T Float](stdDev []T, i int) T {
	if len(stdDev) == 1 {
		return stdDev[0]
	}
	return stdDev[i]
}

// ValuesToCoeffsU writes the coefficients of ValuesToCoeffs (same bits) and their standard
// deviations coeffsStd = sqrt(sum_j (A_kj stdDev_j)^2). stdDev has one entry or len(values)
// entries; errors of two samples are independent.
// Errors: those of ValuesToCoeffs, then InvalidInputError or LengthMismatchError (std_dev),
// then LengthMismatchError (coeffs_std).
func ValuesToCoeffsU[T Float](values, stdDev, coeffs, coeffsStd []T) error {
	if err := ValuesToCoeffs(values, coeffs); err != nil {
		return err
	}
	n := len(values)
	if err := checkStd(stdDev, n); err != nil {
		return err
	}
	if err := checkLen("coeffs_std", len(coeffsStd), n); err != nil {
		return err
	}
	if n == 1 {
		coeffsStd[0] = stdAt(stdDev, 0)
		return nil
	}
	m := n - 1
	mf := fromUsize[T](m)
	scale := T(2 / mf)
	for k := range coeffsStd {
		var s2 T
		for j := 0; j < n; j++ {
			w := T(1)
			if j == 0 || j == m {
				w = 0.5
			}
			t := T(T(piOver((k*j)%(2*m), mf)*w) * stdAt(stdDev, j))
			s2 = T(s2 + T(t*t))
		}
		f := scale
		if k == 0 || k == m {
			f = T(f * 0.5)
		}
		coeffsStd[k] = T(sqrt(s2) * f)
	}
	return nil
}

// CoeffsToValuesU writes the values of CoeffsToValues (same bits) and their standard
// deviations valuesStd = sqrt(sum_k (T_k(x_i) stdDev_k)^2). stdDev has one entry or
// len(coeffs) entries; errors of two coefficients are independent.
// Errors: those of CoeffsToValues, then InvalidInputError or LengthMismatchError (std_dev),
// then LengthMismatchError (values_std).
func CoeffsToValuesU[T Float](coeffs, stdDev, values, valuesStd []T) error {
	if err := CoeffsToValues(coeffs, values); err != nil {
		return err
	}
	n := len(coeffs)
	if err := checkStd(stdDev, n); err != nil {
		return err
	}
	if err := checkLen("values_std", len(valuesStd), n); err != nil {
		return err
	}
	if n == 1 {
		valuesStd[0] = stdAt(stdDev, 0)
		return nil
	}
	m := n - 1
	mf := fromUsize[T](m)
	for i := range valuesStd {
		var s2 T
		for k := 0; k < n; k++ {
			t := T(piOver((i*k)%(2*m), mf) * stdAt(stdDev, k))
			s2 = T(s2 + T(t*t))
		}
		valuesStd[i] = sqrt(s2)
	}
	return nil
}

// EvalSeriesU returns the value of EvalSeries (same bits) and its standard deviation
// sqrt(sum_k (T_k(x) stdDev_k)^2). x is a unit coordinate with no error.
// Errors: those of EvalSeries, then InvalidInputError or LengthMismatchError (std_dev).
func EvalSeriesU[T Float](coeffs, stdDev []T, x T) (value, std T, err error) {
	if value, err = EvalSeries(coeffs, x); err != nil {
		return 0, 0, err
	}
	if err := checkStd(stdDev, len(coeffs)); err != nil {
		return 0, 0, err
	}
	tk, tn := T(1), x
	var s2 T
	for k := range coeffs {
		t := T(tk * stdAt(stdDev, k))
		s2 = T(s2 + T(t*t))
		tk, tn = tn, T(T(T(2*x)*tn)-tk)
	}
	if std, err = notNaN("std_dev", sqrt(s2)); err != nil {
		return 0, 0, err
	}
	return value, std, nil
}

// AmplitudePhase returns the amplitude and phase of re + i im with independent errors reStd
// and imStd (finite, not negative), as amp, ampStd, phase in [-pi, pi] and phaseStd.
// When amp <= sqrt(reStd^2 + imStd^2) the output is zero within its uncertainty, the phase
// has no meaning, and the function returns an InvalidInputError (name amplitude), no number.
// Errors: InvalidInputError for a nonfinite re or im, a bad standard deviation, or a zero output.
func AmplitudePhase[T Float](re, reStd, im, imStd T) (amp, ampStd, phase, phaseStd T, err error) {
	if !isFinite(re) || !isFinite(im) {
		return 0, 0, 0, 0, &InvalidInputError{Name: "re", Reason: "re and im must be finite"}
	}
	for _, s := range []T{reStd, imStd} {
		if !isFinite(s) || s < 0 {
			return 0, 0, 0, 0, &InvalidInputError{Name: "std_dev", Reason: "every std_dev must be finite and not negative"}
		}
	}
	amp = sqrt(T(T(re*re) + T(im*im)))
	noise := sqrt(T(T(reStd*reStd) + T(imStd*imStd)))
	if amp <= noise {
		return 0, 0, 0, 0, &InvalidInputError{Name: "amplitude", Reason: "zero within its uncertainty"}
	}
	a := T(re * reStd)
	b := T(im * imStd)
	ampStd = T(sqrt(T(T(a*a)+T(b*b))) / amp)
	phase = copysign(acos(T(re/amp)), im)
	c := T(re * imStd)
	d := T(im * reStd)
	phaseStd = T(sqrt(T(T(c*c)+T(d*d))) / T(amp*amp))
	for _, v := range []T{amp, ampStd, phase, phaseStd} {
		if _, err := notNaN("re", v); err != nil {
			return 0, 0, 0, 0, err
		}
	}
	return amp, ampStd, phase, phaseStd, nil
}
