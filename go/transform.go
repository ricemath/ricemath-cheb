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

// FastMaxLen is the largest fast transform input. Direct functions keep the 4097 limit.
const FastMaxLen = 1 << 24

func fastLen(n int) error {
	if n == 0 {
		return &EmptySliceError{Name: "input"}
	}
	if n < 0 || n > FastMaxLen {
		return &TooLargeError{Name: "input", Value: n, Max: FastMaxLen}
	}
	return nil
}

// FastWorkLen gives the number of T entries required by each fast transform.
// It accepts lengths 1 through FastMaxLen and returns a length error otherwise.
func FastWorkLen[T Float](n int) (int, error) {
	if err := fastLen(n); err != nil {
		return 0, err
	}
	l := 2 * n
	return 2*l + 4*fftSize(2*l-1), nil
}

func fftSize(n int) int {
	m := 1
	for m < n {
		m *= 2
	}
	return m
}

type fftPair[T Float] struct{ re, im T }

func fftCis[T Float](a float64) fftPair[T] { return fftPair[T]{T(math.Cos(a)), T(math.Sin(a))} }
func fftMul[T Float](a, b fftPair[T]) fftPair[T] {
	return fftPair[T]{T(a.re*b.re) - T(a.im*b.im), T(a.re*b.im) + T(a.im*b.re)}
}
func fftGet[T Float](s []T, j int) fftPair[T]    { return fftPair[T]{s[2*j], s[2*j+1]} }
func fftPut[T Float](s []T, j int, c fftPair[T]) { s[2*j], s[2*j+1] = c.re, c.im }

// The DFT follows exp(-2 pi i j k / n). Restart twiddles every 32 steps.
func fftRadix[T Float](s []T, inverse bool) {
	n := len(s) / 2
	j := 0
	for i := 1; i < n; i++ {
		bit := n / 2
		for j&bit != 0 {
			j ^= bit
			bit /= 2
		}
		j ^= bit
		if i < j {
			s[2*i], s[2*j] = s[2*j], s[2*i]
			s[2*i+1], s[2*j+1] = s[2*j+1], s[2*i+1]
		}
	}
	for size := 2; size <= n; size *= 2 {
		angle := -2 * math.Pi / float64(size)
		if inverse {
			angle = -angle
		}
		step := fftCis[T](angle)
		for base := 0; base < n; base += size {
			tw := fftPair[T]{1, 0}
			for k := 0; k < size/2; k++ {
				if k%32 == 0 {
					tw = fftCis[T](angle * float64(k))
				}
				a, b := fftGet(s, base+k), fftMul(fftGet(s, base+k+size/2), tw)
				fftPut(s, base+k, fftPair[T]{a.re + b.re, a.im + b.im})
				fftPut(s, base+k+size/2, fftPair[T]{a.re - b.re, a.im - b.im})
				tw = fftMul(tw, step)
			}
		}
	}
	if inverse {
		for i := range s {
			s[i] /= T(n)
		}
	}
}

func fftChirp[T Float](j, n int) fftPair[T] {
	//nolint:gosec // Checked transform lengths keep both operands in 0..2^26.
	r := uint64(j) * uint64(j) % uint64(2*n)
	return fftCis[T](-math.Pi * float64(r) / float64(n))
}

func fftRun[T Float](s, work []T) {
	n := len(s) / 2
	if n&(n-1) == 0 {
		fftRadix(s, false)
		return
	}
	m := fftSize(2*n - 1)
	a, b := work[:2*m], work[2*m:4*m]
	clear(a)
	clear(b)
	for j := 0; j < n; j++ {
		c := fftChirp[T](j, n)
		fftPut(a, j, fftMul(fftGet(s, j), c))
		c.im = -c.im
		fftPut(b, j, c)
		if j > 0 {
			fftPut(b, m-j, c)
		}
	}
	fftRadix(a, false)
	fftRadix(b, false)
	for j := 0; j < m; j++ {
		fftPut(a, j, fftMul(fftGet(a, j), fftGet(b, j)))
	}
	fftRadix(a, true)
	for j := 0; j < n; j++ {
		fftPut(s, j, fftMul(fftGet(a, j), fftChirp[T](j, n)))
	}
}

func fastCheck[T Float](input, out, work []T, forward bool) error {
	if err := fastLen(len(input)); err != nil {
		return err
	}
	iname, oname := "coeffs", "values"
	if forward {
		iname, oname = "values", "coeffs"
	}
	for _, x := range input {
		if !isFinite(x) {
			return &InvalidInputError{Name: iname, Reason: "every value must be finite"}
		}
	}
	if err := checkLen(oname, len(out), len(input)); err != nil {
		return err
	}
	needed, err := FastWorkLen[T](len(input))
	if err != nil {
		return err
	}
	if err := checkMinLen("work", len(work), needed); err != nil {
		return err
	}
	return nil
}

func fftPhase[T Float](first bool, k, l int) fftPair[T] {
	if first {
		return fftCis[T](-math.Pi * float64(k) / float64(l))
	}
	return fftPair[T]{1, 0}
}

func fastTransform[T Float](input, out, work []T, first, forward bool) error {
	if err := fastTransformRaw(input, out, work, first, forward); err != nil {
		return err
	}
	return noNaNIn("out", out)
}

func fastTransformRaw[T Float](input, out, work []T, first, forward bool) error {
	if err := fastCheck(input, out, work, forward); err != nil {
		return err
	}
	n := len(input)
	if n == 1 {
		out[0] = input[0]
		return nil
	}
	l := 2 * (n - 1)
	if first {
		l = 2 * n
	}
	s, scratch := work[:2*l], work[2*l:]
	clear(s)
	if forward {
		for j, x := range input {
			fftPut(s, j, fftPair[T]{x, 0})
			mirror := l - j
			if first {
				mirror = l - 1 - j
			}
			if mirror < l {
				fftPut(s, mirror, fftPair[T]{x, 0})
			}
		}
	} else {
		for k, x := range input {
			x = signed(k, x)
			endpoint := k == 0 || (!first && k == n-1)
			if !endpoint {
				x = T(x * 0.5)
			}
			phase := fftPhase[T](first, k, l)
			c := fftPair[T]{T(x * phase.re), T(x * phase.im)}
			fftPut(s, k, c)
			if k > 0 && !endpoint {
				c.im = -c.im
				fftPut(s, l-k, c)
			}
		}
	}
	fftRun(s, scratch)
	for k := range out {
		c := fftGet(s, k)
		if forward {
			phase := fftPhase[T](first, k, l)
			den := n - 1
			if first {
				den = n
			}
			v := fftMul(c, phase).re / T(den)
			if k == 0 || (!first && k == n-1) {
				v = T(v * 0.5)
			}
			out[k] = signed(k, v)
		} else {
			out[k] = c.re
		}
	}
	return nil
}

// ValuesToCoeffsFast is ValuesToCoeffs with an FFT and caller scratch.
// Input and output lengths must match, in 1..FastMaxLen. Inputs must be finite.
// Work needs FastWorkLen entries. Errors precede output writes. Units are unchanged.
// Input, output, and work must be disjoint. Arithmetic rounds in T.
func ValuesToCoeffsFast[T Float](input, out, work []T) error {
	return fastTransform(input, out, work, false, true)
}

// ValuesFirstToCoeffsFast is ValuesFirstToCoeffs with the same fast contract as ValuesToCoeffsFast.
func ValuesFirstToCoeffsFast[T Float](input, out, work []T) error {
	return fastTransform(input, out, work, true, true)
}

// CoeffsToValuesFast is CoeffsToValues with the same fast contract as ValuesToCoeffsFast.
func CoeffsToValuesFast[T Float](input, out, work []T) error {
	return fastTransform(input, out, work, false, false)
}

// CoeffsToValuesFirstFast is CoeffsToValuesFirst with the same fast contract as ValuesToCoeffsFast.
func CoeffsToValuesFirstFast[T Float](input, out, work []T) error {
	return fastTransform(input, out, work, true, false)
}
