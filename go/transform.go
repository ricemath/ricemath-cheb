package cheb

import "math"

func piOver[T Float](r int, den T) T {
	return cos(T(T(fromF64[T](math.Pi)*fromUsize[T](r)) / den))
}

func signed[T Float](k int, c T) T {
	if k%2 == 1 {
		return -c
	}
	return c
}

// ValuesToCoeffs writes the coefficients c_0..c_{n-1} of the degree n-1 polynomial
// that takes values[j] at the n second-kind Chebyshev points in rising order.
// With m = n-1: c_k = (2/m) (-1)^k weighted_sum_j f_j cos(pi j k / m).
// The weighted sum halves the terms j = 0 and j = m, and c_0 and c_m are halved
// again; n = 1 gives c_0 = f_0.
// Coefficients have the unit of the values. Errors, in order: EmptySliceError or
// TooLargeError (values), InvalidInputError (values) for a nonfinite value,
// LengthMismatchError (coeffs).
func ValuesToCoeffs[T Float](values, coeffs []T) error {
	if err := checkValues("values", values); err != nil {
		return err
	}
	if err := checkLen("coeffs", len(coeffs), len(values)); err != nil {
		return err
	}
	n := len(values)
	if n == 1 {
		coeffs[0] = values[0]
		return nil
	}
	m := n - 1
	mf := fromUsize[T](m)
	scale := T(2) / mf
	for k := range coeffs {
		var s T
		for j, v := range values {
			w := v
			if j == 0 || j == m {
				w = T(v * 0.5)
			}
			s += T(piOver(k*j%(2*m), mf) * w)
		}
		ck := T(s * scale)
		if k == 0 || k == m {
			ck = T(ck * 0.5)
		}
		coeffs[k] = signed(k, ck)
	}
	return nil
}

// CoeffsToValues writes the values of the series coeffs at the n = len(coeffs)
// second-kind Chebyshev points in rising order, by the Clenshaw sum at each point.
// It inverts ValuesToCoeffs. Values have the unit of the coefficients.
// Errors, in order: EmptySliceError or TooLargeError (coeffs), InvalidInputError
// (coeffs) for a nonfinite entry, LengthMismatchError (values).
func CoeffsToValues[T Float](coeffs, values []T) error {
	if err := checkValues("coeffs", coeffs); err != nil {
		return err
	}
	if err := checkLen("values", len(values), len(coeffs)); err != nil {
		return err
	}
	for j := range values {
		values[j] = clenshaw(coeffs, pointSecond[T](j, len(coeffs)))
	}
	return nil
}

// ValuesFirstToCoeffs writes the coefficients of the degree n-1 polynomial that
// takes values[j] at the n first-kind Chebyshev points in rising order.
// c_k = (2/n) (-1)^k sum_j f_j cos(pi k (2j+1) / (2n)), and c_0 is halved.
// Coefficients have the unit of the values. Errors, in order: EmptySliceError or
// TooLargeError (values), InvalidInputError (values), LengthMismatchError (coeffs).
func ValuesFirstToCoeffs[T Float](values, coeffs []T) error {
	if err := checkValues("values", values); err != nil {
		return err
	}
	if err := checkLen("coeffs", len(coeffs), len(values)); err != nil {
		return err
	}
	n := len(values)
	den := fromUsize[T](2 * n)
	scale := T(2) / fromUsize[T](n)
	for k := range coeffs {
		var s T
		for j, v := range values {
			s += T(piOver(k*(2*j+1)%(4*n), den) * v)
		}
		ck := T(s * scale)
		if k == 0 {
			ck = T(ck * 0.5)
		}
		coeffs[k] = signed(k, ck)
	}
	return nil
}

// CoeffsToValuesFirst writes the values of the series coeffs at the n = len(coeffs)
// first-kind Chebyshev points in rising order, by the Clenshaw sum at each point.
// It inverts ValuesFirstToCoeffs. Values have the unit of the coefficients.
// Errors, in order: EmptySliceError or TooLargeError (coeffs), InvalidInputError
// (coeffs), LengthMismatchError (values).
func CoeffsToValuesFirst[T Float](coeffs, values []T) error {
	if err := checkValues("coeffs", coeffs); err != nil {
		return err
	}
	if err := checkLen("values", len(values), len(coeffs)); err != nil {
		return err
	}
	for j := range values {
		values[j] = clenshaw(coeffs, pointFirst[T](j, len(coeffs)))
	}
	return nil
}
