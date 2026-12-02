package cheb

// FromFnAdaptive builds a chopped Chebyshev series of f on interval and returns
// its length L. Sizes are n = 17, 33, 65, ... (n_next = 2n-1) up to the largest
// size at most min(len(coeffs), 4097). At each size it samples f at the mapped
// second-kind points, transforms, and sets th = vscale * max(tol, 8 sqrt(n) eps),
// vscale = max |sample|. A size is resolved when every |c_k|, k >= n/2, is at
// most th. At the second of two consecutive resolved sizes, L is one plus the
// largest k with |c_k| > th (1 if none) and coeffs[L:] is set to zero.
// tol is relative to vscale, 0 < tol < 1; f takes interval units. coeffs needs
// 33 entries or more; work needs the largest size that fits in coeffs.
// Errors, before any call of f: InvalidInputError (tol) unless 0 < tol < 1;
// SliceTooShortError (coeffs, needed 33); SliceTooShortError (work). A nonfinite
// sample gives InvalidInputError (f). Without a resolved pair it returns
// NoConvergenceError and leaves the last transform in coeffs[:n].
func FromFnAdaptive[T Float](f func(T) T, interval Interval[T], tol T, coeffs, work []T) (int, error) {
	if err := checkFinite("tol", tol); err != nil {
		return 0, err
	}
	if tol <= 0 || tol >= 1 {
		return 0, &InvalidInputError{Name: "tol", Reason: "must be greater than 0 and less than 1"}
	}
	if err := checkMinLen("coeffs", len(coeffs), 33); err != nil {
		return 0, err
	}
	largest := 17
	for 2*largest-1 <= min(len(coeffs), 4097) {
		largest = 2*largest - 1
	}
	if err := checkMinLen("work", len(work), largest); err != nil {
		return 0, err
	}
	previous := false
	for n := 17; n <= largest; n = 2*n - 1 {
		samples, head := work[:n], coeffs[:n]
		var vscale T
		for j := range samples {
			samples[j] = f(interval.FromUnit(pointSecond[T](j, n)))
			if err := checkFinite("f", samples[j]); err != nil {
				return 0, err
			}
			vscale = fmax(vscale, abs(samples[j]))
		}
		if err := ValuesToCoeffs(samples, head); err != nil {
			return 0, err
		}
		floor := T(T(fromF64[T](8)*sqrt(fromUsize[T](n))) * epsilon[T]())
		th := T(vscale * fmax(tol, floor))
		resolved := true
		for _, c := range head[n/2:] {
			resolved = resolved && abs(c) <= th
		}
		if resolved && previous {
			return chop(coeffs, n, th), nil
		}
		previous = resolved
	}
	return 0, &NoConvergenceError{Reason: "no consecutive resolved sizes within the coefficient capacity"}
}

// chop returns one plus the last k < n with |c_k| > th (1 if none) and zeroes coeffs[length:].
func chop[T Float](coeffs []T, n int, th T) int {
	length := 1
	for k := n - 1; k >= 0; k-- {
		if abs(coeffs[k]) > th {
			length = k + 1
			break
		}
	}
	clear(coeffs[length:])
	return length
}
