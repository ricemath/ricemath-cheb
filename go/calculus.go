package cheb

import "math"

const errCoeffs = "coeffs"

// Derivative writes the coefficients of dp/dt into out (length len(coeffs)).
// Recurrence d_(k-1) = d_(k+1) + 2*k*c_k for k = N-1 down to 1; d_0 is halved;
// all terms are divided by the half width. The last output term is 0.
// The unit is the unit of p per unit of t.
// Errors, in order: EmptySliceError, TooLargeError, InvalidInputError (coeffs); LengthMismatchError (out). Errors leave out unchanged.
func Derivative[T Float](interval Interval[T], coeffs, out []T) error {
	if err := checkValues(errCoeffs, coeffs); err != nil {
		return err
	}
	n := len(coeffs)
	if err := checkLen("out", len(out), n); err != nil {
		return err
	}
	out[n-1] = 0
	for k := n - 1; k >= 1; k-- {
		var higher T
		if k+1 < n {
			higher = out[k+1]
		}
		out[k-1] = higher + T(T(T(2)*fromUsize[T](k))*coeffs[k])
	}
	out[0] = T(out[0] * T(0.5))
	half := interval.HalfWidth()
	for i := range out {
		out[i] /= half
	}
	return nil
}

// Integral writes the antiderivative coefficients into out (length len(coeffs)+1), with F(a) = 0.
// For k = 1..N: out_k = (c_(k-1) - c_(k+1)) / (2*k), with 2*c_0 for k = 1; out_0 makes F(-1) = 0;
// all terms are multiplied by the half width. The unit is the unit of p times the unit of t.
// Errors, in order: EmptySliceError, TooLargeError, InvalidInputError (coeffs); LengthMismatchError (out). Errors leave out unchanged.
func Integral[T Float](interval Interval[T], coeffs, out []T) error {
	if err := checkValues(errCoeffs, coeffs); err != nil {
		return err
	}
	n := len(coeffs)
	if err := checkLen("out", len(out), n+1); err != nil {
		return err
	}
	var constant T
	for k := 1; k <= n; k++ {
		lower := coeffs[k-1]
		if k == 1 {
			lower = T(T(2) * coeffs[0])
		}
		var higher T
		if k+1 < n {
			higher = coeffs[k+1]
		}
		value := T(lower-higher) / T(T(2)*fromUsize[T](k))
		out[k] = value
		if k%2 == 0 {
			constant -= value
		} else {
			constant += value
		}
	}
	out[0] = constant
	half := interval.HalfWidth()
	for i := range out {
		out[i] = T(out[i] * half)
	}
	return nil
}

// DefiniteIntegral returns the integral of p over the interval: half * sum over even k of 2*c_k/(1-k*k).
// The unit is the unit of p times the unit of t.
// Errors: EmptySliceError, TooLargeError or InvalidInputError for coeffs.
func DefiniteIntegral[T Float](interval Interval[T], coeffs []T) (T, error) {
	if err := checkValues(errCoeffs, coeffs); err != nil {
		return 0, err
	}
	var sum T
	for k := 0; k < len(coeffs); k += 2 {
		index := fromUsize[T](k)
		sum += T(T(coeffs[k]*2) / T(1-T(index*index)))
	}
	value := T(interval.HalfWidth() * sum)
	if !isFinite(value) {
		return 0, &InvalidInputError{Name: errCoeffs, Reason: "the integral overflows"}
	}
	return value, nil
}

// DerivativeAt returns dp/dt at t by a Clenshaw-type recurrence on the derivative series, divided by the half width.
// The unit is the unit of p per unit of t.
// Errors, in order: EmptySliceError, TooLargeError, InvalidInputError (coeffs); InvalidInputError (t).
func DerivativeAt[T Float](interval Interval[T], coeffs []T, t T) (T, error) {
	if err := checkValues(errCoeffs, coeffs); err != nil {
		return 0, err
	}
	if err := checkFinite("t", t); err != nil {
		return 0, err
	}
	x := interval.ToUnit(t)
	var next, higher T
	for k := len(coeffs) - 1; k >= 1; k-- {
		value := T(T(fromUsize[T](k)*coeffs[k])+T(T(2*x)*next)) - higher
		next, higher = value, next
	}
	return notNaN(errCoeffs, next/interval.HalfWidth())
}

// DerivativeN writes the coefficients of the m-th derivative d^m p/dt^m into out (length len(coeffs)).
// Each pass applies the recurrence of Derivative in place. If m >= len(coeffs), out is zero.
// The unit is the unit of p per unit of t to the power m.
// Errors, in order: EmptySliceError, TooLargeError, InvalidInputError (coeffs); LengthMismatchError (out);
// InvalidInputError (m) when m is negative (Rust takes an unsigned m). Errors leave out unchanged.
func DerivativeN[T Float](interval Interval[T], coeffs []T, m int, out []T) error {
	if err := checkValues(errCoeffs, coeffs); err != nil {
		return err
	}
	n := len(coeffs)
	if err := checkLen("out", len(out), n); err != nil {
		return err
	}
	if m < 0 {
		return &InvalidInputError{Name: "m", Reason: "must not be negative"}
	}
	if m >= n {
		clear(out)
		return nil
	}
	copy(out, coeffs)
	half := interval.HalfWidth()
	for range m {
		var next, higher T
		for k := n - 1; k >= 0; k-- {
			saved := next
			next = higher + T(T(T(2)*fromUsize[T](k))*out[k])
			higher = saved
			if k == 0 {
				saved = T(saved * T(0.5))
			}
			out[k] = saved / half
		}
	}
	return nil
}

// IntegralBetween returns the integral of p from u to v: half * (P(x_v) - P(x_u)) with a Clenshaw-type
// primitive P. The unit is the unit of p times the unit of t.
// Errors, in order: EmptySliceError, TooLargeError, InvalidInputError (coeffs); InvalidInputError (u); InvalidInputError (v).
func IntegralBetween[T Float](interval Interval[T], coeffs []T, u, v T) (T, error) {
	if err := checkValues(errCoeffs, coeffs); err != nil {
		return 0, err
	}
	if err := checkFinite("u", u); err != nil {
		return 0, err
	}
	if err := checkFinite("v", v); err != nil {
		return 0, err
	}
	pv, pu := primitive(interval, coeffs, v), primitive(interval, coeffs, u)
	return notNaN(errCoeffs, T(interval.HalfWidth()*T(pv-pu)))
}

func primitive[T Float](interval Interval[T], coeffs []T, t T) T {
	x := interval.ToUnit(t)
	var next, higher T
	for k := len(coeffs); k >= 1; k-- {
		lower := coeffs[k-1]
		if k == 1 {
			lower = T(lower * 2)
		}
		var upper T
		if k+1 < len(coeffs) {
			upper = coeffs[k+1]
		}
		value := T(T(T(lower-upper)/T(T(2)*fromUsize[T](k)))+T(T(2*x)*next)) - higher
		next, higher = value, next
	}
	return T(x*next) - higher
}

// ClenshawCurtisWeights writes the weights of the rule on the second-kind nodes (n = len(out)) so that
// the sum of w_j*f(x_j) approximates the integral over [-1, 1]. Weights are dimensionless.
// Errors: EmptySliceError or TooLargeError for out.
func ClenshawCurtisWeights[T Float](out []T) error { return quadratureWeights(out, false) }

// FejerWeights writes the weights of Fejer's first rule on the first-kind nodes (n = len(out)) so that
// the sum of w_j*f(x_j) approximates the integral over [-1, 1]. Weights are dimensionless.
// Errors: EmptySliceError or TooLargeError for out.
func FejerWeights[T Float](out []T) error { return quadratureWeights(out, true) }

func quadratureWeights[T Float](out []T, first bool) error {
	n := len(out)
	if err := checkSlice("out", n); err != nil {
		return err
	}
	m := max(n-1, 1)
	if first {
		m = n
	}
	for j := 0; j < (n+1)/2; j++ {
		weight := T(T(weightSum[T](n, m, j, first)*2) / fromUsize[T](m))
		if !first && n > 1 && j == 0 {
			weight = T(weight * T(0.5))
		}
		out[j] = weight
		out[n-1-j] = weight
	}
	return nil
}

func weightSum[T Float](n, m, j int, first bool) T {
	sum := T(1)
	den, node := m, j
	if first {
		den, node = 2*n, 2*j+1
	}
	for k := 2; k < n; k += 2 {
		r := (k * node) % (2 * den)
		angle := T(T(math.Pi)*fromUsize[T](r)) / fromUsize[T](den)
		index := fromUsize[T](k)
		term := T(T(2)/T(1-T(index*index))) * cos(angle)
		if !first && k == n-1 {
			term = T(term * T(0.5))
		}
		sum += T(term)
	}
	return sum
}
