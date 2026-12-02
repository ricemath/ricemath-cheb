package cheb

const maxOrder = 256

// trimDegree returns the scale max|c| and the degree: the largest index with
// |c_k| > EPSILON*scale.
func trimDegree[T Float](coeffs []T) (scale T, d int) {
	for _, c := range coeffs {
		scale = fmax(scale, abs(c))
	}
	threshold := T(epsilon[T]() * scale)
	for k := len(coeffs) - 1; k >= 0; k-- {
		if abs(coeffs[k]) > threshold {
			return scale, k
		}
	}
	return scale, 0
}

func checkDegree(d int) error {
	if d > maxOrder {
		return &TooLargeError{Name: "coeffs", Value: d, Max: maxOrder}
	}
	return nil
}

// Roots writes the real roots of the Chebyshev series coeffs on interval to out,
// in rising order, and returns their count. The degree d is the largest index
// with |c_k| > EPSILON*max|c|. A nonzero constant has no roots; a linear series
// gives -c0/c1; higher degrees use the eigenvalues of the colleague matrix. An
// eigenvalue is kept when |im| <= tau and -1-tau <= re <= 1+tau, tau =
// 8*sqrt(EPSILON); it is clamped to [-1, 1], polished by at most two Newton
// steps, sorted and mapped by FromUnit. Roots have the unit of interval. out
// needs d entries and work needs d*d+2*d. Double roots have no accuracy promise.
// Errors in order: EmptySliceError, TooLargeError, InvalidInputError (coeffs,
// nonfinite or all zero), TooLargeError (coeffs, degree > 256),
// SliceTooShortError (out), SliceTooShortError (work), NoConvergenceError.
func Roots[T Float](interval Interval[T], coeffs, out, work []T) (int, error) {
	if err := checkValues("coeffs", coeffs); err != nil {
		return 0, err
	}
	scale, d := trimDegree(coeffs)
	if scale == 0 {
		return 0, &InvalidInputError{Name: "coeffs", Reason: "must not all be zero"}
	}
	if err := checkDegree(d); err != nil {
		return 0, err
	}
	if err := checkMinLen("out", len(out), d); err != nil {
		return 0, err
	}
	if err := checkMinLen("work", len(work), d*d+2*d); err != nil {
		return 0, err
	}
	if d == 0 {
		return 0, nil
	}
	h, rest := work[:d*d], work[d*d:d*d+2*d]
	re, im := rest[:d], rest[d:]
	if d == 1 {
		re[0], im[0] = -coeffs[0]/coeffs[1], 0
	} else {
		fillCompanion(h, coeffs, d)
		if err := HessenbergEigenvalues(h, d, re, im); err != nil {
			return 0, err
		}
	}
	count := keepRoots(coeffs[:d+1], scale, re, im, out)
	for i := range out[:count] {
		out[i] = interval.FromUnit(out[i])
	}
	return count, nil
}

// keepRoots selects, polishes and sorts the real eigenvalues into out.
func keepRoots[T Float](poly []T, scale T, re, im, out []T) int {
	d := len(poly) - 1
	tau := T(fromUsize[T](8) * sqrt(epsilon[T]()))
	count := 0
	for i := range d {
		if abs(im[i]) <= tau && re[i] >= -1-tau && re[i] <= 1+tau {
			x := fmin(fmax(re[i], -1), 1)
			if d > 1 {
				x = polish(poly, scale, x)
			}
			insertSorted(out, count, x)
			count++
		}
	}
	return count
}

// fillCompanion writes the scaled companion matrix (Hessenberg form) into h (d*d, d > 1).
func fillCompanion[T Float](h, coeffs []T, d int) {
	clear(h)
	h[d] = 1
	for k := 1; k < d-1; k++ {
		h[(k-1)*d+k] = 0.5
		h[(k+1)*d+k] = 0.5
	}
	h[(d-2)*d+d-1] = 0.5
	for j := range d {
		h[j*d+d-1] -= T(coeffs[j]/coeffs[d]) * 0.5
	}
}

// polish takes at most two Newton steps, each kept only if it stays in [-1, 1]
// and lowers |p|.
func polish[T Float](poly []T, scale, start T) T {
	x := start
	for range 2 {
		p, dp := valueDerivative(poly, scale, x)
		if dp == 0 {
			break
		}
		next := x - p/dp
		if isNaN(next) || next < -1 || next > 1 {
			break
		}
		if q, _ := valueDerivative(poly, scale, next); abs(q) >= abs(p) {
			break
		}
		x = next
	}
	return x
}

// insertSorted keeps out[:count+1] sorted after the insertion of x.
func insertSorted[T Float](out []T, count int, x T) {
	j := count
	for j > 0 && out[j-1] > x {
		out[j] = out[j-1]
		j--
	}
	out[j] = x
}

// valueDerivative differentiates the Clenshaw recurrence; scaling keeps large
// coefficients finite.
func valueDerivative[T Float](coeffs []T, scale, x T) (value, slope T) {
	var b1, b2, db1, db2 T
	for k := len(coeffs) - 1; k >= 1; k-- {
		b := T(coeffs[k]/scale) + T(T(2)*x*b1) - b2
		db := T(T(2)*b1) + T(T(2)*x*db1) - db2
		b2, b1 = b1, b
		db2, db1 = db1, db
	}
	return T(coeffs[0]/scale) + T(x*b1) - b2, b1 + T(x*db1) - db2
}

// SeriesExtrema returns [t_min, min, t_max, max] of the series on the closed
// interval. Candidates are the ends and the real roots of the derivative of the
// trimmed series. Equal values keep the smallest coordinate. Coordinates have the
// unit of interval, values the unit of coeffs. work needs n+d*d+2*d entries, n =
// len(coeffs), d the degree after the trim rule of Roots; the derivative uses the
// first n entries. Errors in order: those of Roots for coeffs (a zero series is
// allowed), TooLargeError (coeffs, degree > 256), SliceTooShortError (work);
// NoConvergenceError passes through.
func SeriesExtrema[T Float](interval Interval[T], coeffs, work []T) ([4]T, error) {
	if err := checkValues("coeffs", coeffs); err != nil {
		return [4]T{}, err
	}
	_, d := trimDegree(coeffs)
	if err := checkDegree(d); err != nil {
		return [4]T{}, err
	}
	n := len(coeffs)
	if err := checkMinLen("work", len(work), n+d*d+2*d); err != nil {
		return [4]T{}, err
	}
	a := interval.A()
	value, err := EvalSeriesOn(interval, coeffs, a)
	if err != nil {
		return [4]T{}, err
	}
	result := [4]T{a, value, a, value}
	var candidates []T
	if d > 1 {
		deriv, rest := work[:n], work[n:]
		out := rest[:d]
		if err := Derivative(interval, coeffs[:d+1], deriv[:d+1]); err != nil {
			return [4]T{}, err
		}
		count, err := Roots(interval, deriv[:d+1], out, rest[d:])
		if err != nil {
			return [4]T{}, err
		}
		candidates = append(candidates, out[:count]...)
	}
	return scanExtrema(interval, coeffs, append(candidates, interval.B()), result)
}

// scanExtrema updates result with the series values at the candidates.
func scanExtrema[T Float](interval Interval[T], coeffs, candidates []T, result [4]T) ([4]T, error) {
	for _, t := range candidates {
		y, err := EvalSeriesOn(interval, coeffs, t)
		if err != nil {
			return [4]T{}, err
		}
		if y < result[1] || (y == result[1] && t < result[0]) {
			result[0], result[1] = t, y
		}
		if y > result[3] || (y == result[3] && t < result[2]) {
			result[2], result[3] = t, y
		}
	}
	return result, nil
}
