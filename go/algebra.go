package cheb

// SeriesAdd writes out[k] = a[k]+b[k] with zero padding in the unit coordinate.
// Checks: a, b (EmptySlice, TooLarge, InvalidInput), out (LengthMismatch,
// needs max(len(a), len(b)) entries). Errors leave out unchanged.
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

// SeriesMultiply writes the truncated unit-coordinate product T_i*T_j =
// (T_(i+j)+T_|i-j|)/2, with zero padding. Checks: a, b (EmptySlice, TooLarge,
// InvalidInput), out (EmptySlice, TooLarge). Errors leave out unchanged.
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
			diff := max(i-j, j-i)
			if diff < len(out) {
				out[diff] += p
			}
		}
	}
	return nil
}

// SeriesMultiplyX uses x*T_0 = T_1, x*T_k = (T_(k-1)+T_(k+1))/2 at x=(t-mid)/half.
// Checks: coeffs (EmptySlice, TooLarge, InvalidInput), out (LengthMismatch,
// needs len(coeffs)+1 entries). Errors leave out unchanged.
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

// SeriesFromMonomial converts sum(a[k]*x^k) to sum(out[k]*T_k(x)) at x=(t-mid)/half.
// Large lengths can lose precision. Checks: a (EmptySlice, TooLarge, InvalidInput),
// out (LengthMismatch, needs len(a) entries). Errors leave out unchanged.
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

// SeriesToMonomial converts sum(coeffs[k]*T_k(x)) to sum(out[k]*x^k) at x=(t-mid)/half
// using T_(k+1)=2*x*T_k-T_(k-1). Large lengths can lose precision. Checks: coeffs
// (EmptySlice, TooLarge, InvalidInput), out (LengthMismatch, needs n=len(coeffs)),
// work (SliceTooShort, needs 2*n). Extra work and buffers on error stay unchanged.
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
