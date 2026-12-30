package cheb

func weightSecond[T Float](j, n int) T {
	magnitude := T(1)
	if n > 1 && (j == 0 || j == n-1) {
		magnitude = 0.5
	}
	if j%2 == 0 {
		return magnitude
	}
	return -magnitude
}

func weightFirst[T Float](j, n int) T {
	magnitude := sinePoint[T](2*j+1, 2*n, false)
	if j%2 == 0 {
		return magnitude
	}
	return -magnitude
}

// BarycentricWeightsSecond writes the second-kind weights for n = len(out) points:
// w_j = (-1)^j, each end halved when n > 1; n = 1 gives 1. The weights have no unit.
// Errors: EmptySliceError (out) when out is empty; TooLargeError (out) when
// len(out) > 4097. The output is unchanged on error.
func BarycentricWeightsSecond[T Float](out []T) error {
	if err := checkSlice("out", len(out)); err != nil {
		return err
	}
	for j := range out {
		out[j] = weightSecond[T](j, len(out))
	}
	return nil
}

// BarycentricWeightsFirst writes the first-kind weights for n = len(out) points:
// w_j = (-1)^j sin(pi (2j+1) / (2n)). The weights have no unit.
// Errors: EmptySliceError (out) when out is empty; TooLargeError (out) when
// len(out) > 4097. The output is unchanged on error.
func BarycentricWeightsFirst[T Float](out []T) error {
	if err := checkSlice("out", len(out)); err != nil {
		return err
	}
	for j := range out {
		out[j] = weightFirst[T](j, len(out))
	}
	return nil
}

// kindFuncs returns the point and weight functions of a point kind.
func kindFuncs[T Float](first bool) (point, weight func(j, n int) T) {
	if first {
		return pointFirst[T], weightFirst[T]
	}
	return pointSecond[T], weightSecond[T]
}

func interpolate[T Float](values []T, x T, first bool) (T, error) {
	if err := checkValues("values", values); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	point, weight := kindFuncs[T](first)
	n := len(values)
	var numerator, denominator T
	for j, value := range values {
		pj := point(j, n)
		if x == pj {
			return value, nil
		}
		term := weight(j, n) / (x - pj)
		numerator += T(term * value)
		denominator += term
	}
	return numerator / denominator, nil
}

// BarycentricEval evaluates at x the interpolant of values at the second-kind
// points: p(x) = sum_j(w_j v_j / (x-x_j)) / sum_j(w_j / (x-x_j)). At a point it
// returns values[j] exactly. x is dimensionless; accuracy is stated on [-1, 1].
// Errors in order: EmptySliceError, TooLargeError, InvalidInputError (values,
// nonfinite), then InvalidInputError (x, nonfinite).
func BarycentricEval[T Float](values []T, x T) (T, error) {
	return checked(interpolate(values, x, false))
}

// BarycentricEvalFirst evaluates at x the interpolant of values at the first-kind
// points: p(x) = sum_j(w_j v_j / (x-x_j)) / sum_j(w_j / (x-x_j)). At a point it
// returns values[j] exactly. x is dimensionless; accuracy is stated on [-1, 1].
// Errors in order: EmptySliceError, TooLargeError, InvalidInputError (values,
// nonfinite), then InvalidInputError (x, nonfinite).
func BarycentricEvalFirst[T Float](values []T, x T) (T, error) {
	return checked(interpolate(values, x, true))
}

func derivative[T Float](values []T, x T, first bool) (T, error) {
	if err := checkValues("values", values); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	n := len(values)
	if n == 1 {
		return 0, nil
	}
	point, weight := kindFuncs[T](first)
	for k := range values {
		if x == point(k, n) {
			return nodeDerivative(values, x, k, first), nil
		}
	}
	p, err := interpolate(values, x, first)
	if err != nil {
		return 0, err
	}
	var numerator, denominator T
	for j, value := range values {
		delta := x - point(j, n)
		term := weight(j, n) / delta
		numerator += T(term*(p-value)) / delta
		denominator += term
	}
	return numerator / denominator, nil
}

// nodeDerivative is the derivative at the node k, x = point k.
func nodeDerivative[T Float](values []T, x T, k int, first bool) T {
	point, weight := kindFuncs[T](first)
	n := len(values)
	var sum T
	for j, value := range values {
		if j != k {
			ratio := weight(j, n) / weight(k, n)
			sum += T(ratio*(value-values[k])) / (x - point(j, n))
		}
	}
	return sum
}

// BarycentricDerivative evaluates at x the derivative of the interpolant of values
// at the second-kind points. One sample gives 0. x is dimensionless; the result has
// the unit of values. Errors: as BarycentricEval (values first, then x).
func BarycentricDerivative[T Float](values []T, x T) (T, error) {
	return checked(derivative(values, x, false))
}

// BarycentricDerivativeFirst evaluates at x the derivative of the interpolant of
// values at the first-kind points. One sample gives 0. x is dimensionless; the
// result has the unit of values. Errors: as BarycentricEval (values first, then x).
func BarycentricDerivativeFirst[T Float](values []T, x T) (T, error) {
	return checked(derivative(values, x, true))
}

// checked passes a result and turns a NaN result into an error.
func checked[T Float](v T, err error) (T, error) {
	if err != nil {
		return 0, err
	}
	return notNaN("values", v)
}
