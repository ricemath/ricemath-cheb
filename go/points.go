package cheb

import "math"

// sinePoint returns sin(pi*num/den), negated when neg is set (den > 0).
func sinePoint[T Float](num, den int, neg bool) T {
	s := sin(T(fromF64[T](math.Pi)*fromUsize[T](num)) / fromUsize[T](den))
	if neg {
		return -s
	}
	return s
}

// pointSecond returns point j of the n second-kind points (j < n, n >= 1).
func pointSecond[T Float](j, n int) T {
	if n == 1 {
		return 0
	}
	m := n - 1
	switch {
	case j == 0:
		return -1
	case j == m:
		return 1
	case 2*j < m:
		return sinePoint[T](m-2*j, 2*m, true)
	default:
		return sinePoint[T](2*j-m, 2*m, false)
	}
}

// pointFirst returns point j of the n first-kind points (j < n, n >= 1).
func pointFirst[T Float](j, n int) T {
	p := 2*j + 1
	if p < n {
		return sinePoint[T](n-p, 2*n, true)
	}
	return sinePoint[T](p-n, 2*n, false)
}

// ChebyshevPointsFirst writes the n = len(out) first-kind Chebyshev points
// x_j = -cos(pi (2j+1) / (2n)) in rising order. They are dimensionless, lie in
// [-1, 1], are symmetric to the last bit, and the middle point of an odd n is 0.
// Errors: EmptySliceError (out) when out is empty; TooLargeError (out) when
// len(out) > 4097.
func ChebyshevPointsFirst[T Float](out []T) error {
	if err := checkSlice("out", len(out)); err != nil {
		return err
	}
	for j := range out {
		out[j] = pointFirst[T](j, len(out))
	}
	return nil
}

// ChebyshevPointsSecond writes the n = len(out) second-kind Chebyshev points
// x_j = -cos(pi j / (n-1)) in rising order; n = 1 gives the one point 0. They are
// dimensionless, the ends are -1 and 1 exactly, and the set is symmetric.
// Errors: EmptySliceError (out) when out is empty; TooLargeError (out) when
// len(out) > 4097.
func ChebyshevPointsSecond[T Float](out []T) error {
	if err := checkSlice("out", len(out)); err != nil {
		return err
	}
	for j := range out {
		out[j] = pointSecond[T](j, len(out))
	}
	return nil
}
