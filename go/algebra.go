package cheb

// SeriesAdd writes out[k] = a[k] + b[k], padding the shorter input with zero.
// Coefficients use the same unit coordinate x in [-1, 1]. The output length must
// equal max(len(a), len(b)). It checks a, then b for EmptySlice, TooLarge, and
// InvalidInput; then out for LengthMismatch. Errors leave out unchanged.
func SeriesAdd[T Float](a, b, out []T) error {
	if err := checkValues("a", a); err != nil {
		return err
	}
	if err := checkValues("b", b); err != nil {
		return err
	}
	if err := checkLen("out", len(out), max(len(a), len(b))); err != nil {
		return err
	}
	for k := range out {
		var ak, bk T
		if k < len(a) {
			ak = a[k]
		}
		if k < len(b) {
			bk = b[k]
		}
		out[k] = ak + bk
	}
	return nil
}

// SeriesMultiply writes the truncated product using
// T_i(x)*T_j(x) = (T_(i+j)(x)+T_|i-j|(x))/2, in the unit coordinate x.
// Extra output slots are zero. It checks a, then b for EmptySlice, TooLarge,
// and InvalidInput; then out for EmptySlice and TooLarge. Errors leave out
// unchanged. Each slice has 1 to 4097 entries.
func SeriesMultiply[T Float](a, b, out []T) error {
	if err := checkValues("a", a); err != nil {
		return err
	}
	if err := checkValues("b", b); err != nil {
		return err
	}
	if err := checkSlice("out", len(out)); err != nil {
		return err
	}
	clear(out)
	for i, ai := range a {
		for j, bj := range b {
			p := T(ai*bj) * T(.5)
			if sum := i + j; sum < len(out) {
				out[sum] += p
			}
			diff := i - j
			if diff < 0 {
				diff = -diff
			}
			if diff < len(out) {
				out[diff] += p
			}
		}
	}
	return nil
}

// SeriesMultiplyX multiplies by the unit coordinate x = (t-mid)/half.
// It uses x*T_0 = T_1 and x*T_k = (T_(k-1)+T_(k+1))/2 for k > 0.
// It checks coeffs for EmptySlice, TooLarge, and InvalidInput; then out for
// LengthMismatch. The output needs len(coeffs)+1 slots, up to 4098.
// Errors leave out unchanged. No interval scale is applied.
func SeriesMultiplyX[T Float](coeffs, out []T) error {
	if err := checkValues("coeffs", coeffs); err != nil {
		return err
	}
	if err := checkLen("out", len(out), len(coeffs)+1); err != nil {
		return err
	}
	copy(out, coeffs)
	out[len(out)-1] = 0
	multiplyXInPlace(out)
	return nil
}

func multiplyXInPlace[T Float](out []T) {
	var left T
	for k, old := range out {
		var right T
		if k+1 < len(out) {
			right = T(out[k+1] * T(.5))
		}
		term := left
		if k != 1 {
			term = T(left * T(.5))
		}
		out[k] = right + term
		left = old
	}
}

// SeriesFromMonomial converts sum(a[k]*x^k) to sum(out[k]*T_k(x)) by Horner
// steps in the unit coordinate x = (t-mid)/half. Conversion can lose precision
// at large lengths. It checks a for EmptySlice, TooLarge, and InvalidInput;
// then out for LengthMismatch. Errors leave out unchanged. Both lengths must
// be equal and in [1, 4097].
func SeriesFromMonomial[T Float](a, out []T) error {
	if err := checkValues("a", a); err != nil {
		return err
	}
	if err := checkLen("out", len(out), len(a)); err != nil {
		return err
	}
	clear(out)
	for j := len(a) - 1; j >= 0; j-- {
		multiplyXInPlace(out)
		out[0] += a[j]
	}
	return nil
}

// SeriesToMonomial converts sum(coeffs[k]*T_k(x)) to sum(out[k]*x^k) using
// T_(k+1) = 2*x*T_k-T_(k-1), in the unit coordinate x = (t-mid)/half.
// Conversion can lose precision at large lengths. It checks coeffs for
// EmptySlice, TooLarge, and InvalidInput; out for LengthMismatch; then work
// for SliceTooShort. Output needs len(coeffs) slots and work needs at least
// 2*len(coeffs). Extra work slots are unchanged. Errors change neither buffer.
func SeriesToMonomial[T Float](coeffs, out, work []T) error {
	n := len(coeffs)
	if err := checkValues("coeffs", coeffs); err != nil {
		return err
	}
	if err := checkLen("out", len(out), n); err != nil {
		return err
	}
	if err := checkMinLen("work", len(work), 2*n); err != nil {
		return err
	}
	previous, current := work[:n], work[n:2*n]
	clear(previous)
	clear(current)
	current[0] = 1
	clear(out)
	for k, c := range coeffs {
		for j, power := range current {
			out[j] = T(c*power) + out[j]
		}
		for j, old := range previous {
			var power T
			if j > 0 {
				power = current[j-1]
			}
			if k == 0 {
				previous[j] = power
			} else {
				previous[j] = T(T(2)*power) - old
			}
		}
		previous, current = current, previous
	}
	return nil
}
