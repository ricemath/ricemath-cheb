package cheb

// HessenbergEigenvalues computes lambda from det(h-lambda*I)=0 with Francis QR.
// The eigenvalues re+i*im have the units of h. They are sorted by real part,
// then imaginary part. The row-major n*n matrix h is overwritten. Entries below
// the first subdiagonal are ignored and cleared. The outputs must have length n.
// Errors, in order: EmptySliceError (h) for n=0, InvalidInputError (n) for n<0,
// TooLargeError (n) for n>256, LengthMismatchError (h, re, im), and
// InvalidInputError (h) for a nonfinite band entry. NoConvergenceError reports
// reason "Francis QR" after 30*n steps. Validation errors preserve the buffers.
func HessenbergEigenvalues[T Float](h []T, n int, re, im []T) error {
	if n == 0 {
		return &EmptySliceError{Name: "h"}
	}
	if n < 0 {
		return &InvalidInputError{Name: "n", Reason: "must be nonnegative"}
	}
	if n > 256 {
		return &TooLargeError{Name: "n", Value: n, Max: 256}
	}
	if err := checkLen("h", len(h), n*n); err != nil {
		return err
	}
	if err := checkLen("re", len(re), n); err != nil {
		return err
	}
	if err := checkLen("im", len(im), n); err != nil {
		return err
	}
	if err := eigenCheckBand(h, n); err != nil {
		return err
	}
	for i := 2; i < n; i++ {
		for j := 0; j < i-1; j++ {
			h[i*n+j] = 0
		}
	}
	factor := eigenScaleToUnit(h, n)
	if err := eigenDriveQR(h, n, re, im); err != nil {
		return err
	}
	if factor != 1 {
		for k := range n {
			re[k] = re[k] * factor
			im[k] = im[k] * factor
		}
	}
	eigenSortPairs(re, im)
	return nil
}

func eigenCheckBand[T Float](h []T, n int) error {
	for i := range n {
		for j := max(i-1, 0); j < n; j++ {
			if err := checkFinite("h", h[i*n+j]); err != nil {
				return err
			}
		}
	}
	return nil
}

// Powers of two preserve the entries exactly during normalization.
func eigenScaleToUnit[T Float](h []T, n int) T {
	var largest T
	for i := range n {
		for j := max(i-1, 0); j < n; j++ {
			largest = fmax(largest, abs(h[i*n+j]))
		}
	}
	if largest == 0 {
		return 1
	}
	factor, guard := T(1), 0
	for largest >= 2 && guard < 4096 {
		eigenScaleBand(h, n, T(0.5))
		largest = largest * T(0.5)
		factor = factor * 2
		guard++
	}
	for largest < 1 && largest > 0 && guard < 8192 {
		eigenScaleBand(h, n, T(2))
		largest = largest * 2
		factor = factor * T(0.5)
		guard++
	}
	return factor
}

func eigenScaleBand[T Float](h []T, n int, factor T) {
	for i := range n {
		for j := max(i-1, 0); j < n; j++ {
			h[i*n+j] = h[i*n+j] * factor
		}
	}
}

func eigenDriveQR[T Float](h []T, n int, re, im []T) error {
	total, since, high := 0, 0, n-1
	for {
		norm := T(-1)
		for high > 0 && eigenSubdiagonalSmall(h, n, high, high, &norm) {
			re[high], im[high] = h[high*n+high], 0
			h[high*n+high-1] = 0
			high--
			since, norm = 0, -1
		}
		if high == 0 {
			re[0], im[0] = h[0], 0
			return nil
		}
		norm = -1
		if high == 1 || eigenSubdiagonalSmall(h, n, high-1, high, &norm) {
			i := high - 1
			re[i], im[i], re[i+1], im[i+1] = eigenQuadratic(h[i*n+i], h[i*n+i+1], h[(i+1)*n+i], h[(i+1)*n+i+1])
			if high >= 2 {
				h[(high-1)*n+high-2] = 0
			}
			if high == 1 {
				return nil
			}
			high -= 2
			since = 0
			continue
		}
		low := eigenUnreducedStart(h, n, high)
		if total >= 30*n {
			return &NoConvergenceError{Reason: "Francis QR"}
		}
		total++
		since++
		sum, product := eigenShiftPair(h, n, high, since)
		eigenFrancisStep(h, n, low, high, sum, product)
	}
}

func eigenSubdiagonalSmall[T Float](h []T, n, i, high int, norm *T) bool {
	sub := abs(h[i*n+i-1])
	diag := abs(h[(i-1)*n+i-1]) + abs(h[i*n+i])
	scale := diag
	if diag == 0 {
		if *norm < 0 {
			*norm = eigenBlockFrobenius(h, n, high)
		}
		scale = *norm
	}
	return sub <= T(epsilon[T]()*scale)
}

func eigenBlockFrobenius[T Float](h []T, n, high int) T {
	var sum T
	for i := 0; i <= high; i++ {
		for j := max(i-1, 0); j <= high; j++ {
			a := h[i*n+j]
			sum = sum + T(a*a)
		}
	}
	return sqrt(sum)
}

func eigenUnreducedStart[T Float](h []T, n, high int) int {
	low, norm := high, T(-1)
	for low > 0 && !eigenSubdiagonalSmall(h, n, low, high, &norm) {
		low--
	}
	if low > 0 {
		h[low*n+low-1] = 0
	}
	return low
}

func eigenShiftPair[T Float](h []T, n, high, since int) (T, T) {
	if since == 10 || since == 20 {
		ex := abs(h[high*n+high-1]) + abs(h[(high-1)*n+high-2])
		shift := h[high*n+high] + ex
		return shift + shift, shift * shift
	}
	a, b := h[(high-1)*n+high-1], h[(high-1)*n+high]
	c, d := h[high*n+high-1], h[high*n+high]
	return a + d, T(a*d) - T(b*c)
}

// Chase the length-three bulge, then finish with a length-two reflector.
func eigenFrancisStep[T Float](h []T, n, low, high int, sum, product T) {
	h00, h10 := h[low*n+low], h[(low+1)*n+low]
	h01, h11 := h[low*n+low+1], h[(low+1)*n+low+1]
	x := T(T(h00*h00)+T(h01*h10)) - T(sum*h00) + product
	y := h10 * (h00 + h11 - sum)
	z := h10 * h[(low+2)*n+low+1]
	for k := low; k < high-1; k++ {
		if k > low {
			col := k - 1
			x, y, z = h[k*n+col], h[(k+1)*n+col], h[(k+2)*n+col]
		}
		r := eigenReflector(x, y, z, 3)
		c0 := k
		if k > low {
			c0--
		}
		eigenApplyLeft(h, n, k, r, c0, high)
		eigenApplyRight(h, n, k, r, low, min(k+3, high))
		if k > low {
			h[(k+1)*n+k-1], h[(k+2)*n+k-1] = 0, 0
		}
	}
	col := high - 2
	x, y = h[(high-1)*n+col], h[high*n+col]
	r := eigenReflector(x, y, T(0), 2)
	eigenApplyLeft(h, n, high-1, r, col, high)
	eigenApplyRight(h, n, high-1, r, low, high)
	h[high*n+col] = 0
}

type eigenReflection[T Float] struct {
	tau, v1, v2 T
	length      int
}

func eigenReflector[T Float](x, y, z T, length int) eigenReflection[T] {
	r := eigenReflection[T]{length: length}
	sigma := y * y
	if length == 3 {
		sigma = sigma + T(z*z)
	}
	if sigma == 0 {
		return r
	}
	norm := sqrt(T(x*x) + sigma)
	beta := norm
	if x >= 0 {
		beta = -norm
	}
	denom := x - beta
	if denom == 0 || beta == 0 {
		return r
	}
	r.tau, r.v1 = (beta-x)/beta, y/denom
	if length == 3 {
		r.v2 = z / denom
	}
	return r
}

func eigenApplyLeft[T Float](h []T, n, row int, r eigenReflection[T], c0, c1 int) {
	if r.tau == 0 {
		return
	}
	for j := c0; j <= c1; j++ {
		dot := h[row*n+j]
		dot = dot + T(r.v1*h[(row+1)*n+j])
		if r.length == 3 {
			dot = dot + T(r.v2*h[(row+2)*n+j])
		}
		step := r.tau * dot
		h[row*n+j] = h[row*n+j] - step
		h[(row+1)*n+j] = h[(row+1)*n+j] - T(r.v1*step)
		if r.length == 3 {
			h[(row+2)*n+j] = h[(row+2)*n+j] - T(r.v2*step)
		}
	}
}

func eigenApplyRight[T Float](h []T, n, col int, r eigenReflection[T], r0, r1 int) {
	if r.tau == 0 {
		return
	}
	for i := r0; i <= r1; i++ {
		base := i*n + col
		dot := h[base]
		dot = dot + T(h[base+1]*r.v1)
		if r.length == 3 {
			dot = dot + T(h[base+2]*r.v2)
		}
		step := r.tau * dot
		h[base] = h[base] - step
		h[base+1] = h[base+1] - T(r.v1*step)
		if r.length == 3 {
			h[base+2] = h[base+2] - T(r.v2*step)
		}
	}
}

func eigenQuadratic[T Float](a, b, c, d T) (T, T, T, T) {
	scale := fmax(fmax(fmax(fmax(abs(a), abs(b)), abs(c)), abs(d)), 1)
	a, b, c, d = a/scale, b/scale, c/scale, d/scale
	trace := a + d
	det := T(a*d) - T(b*c)
	disc := T(trace*trace) - T(T(T(2)*T(2))*det)
	if disc >= 0 {
		root := sqrt(disc)
		var r1, r2 T
		if trace >= 0 {
			r1 = (trace + root) * T(0.5)
		} else {
			r1 = (trace - root) * T(0.5)
		}
		if r1 != 0 {
			r2 = det / r1
		}
		return r1 * scale, 0, r2 * scale, 0
	}
	real := T(trace*T(0.5)) * scale
	imag := T(sqrt(-disc)*T(0.5)) * scale
	return real, -imag, real, imag
}

func eigenSortPairs[T Float](re, im []T) {
	for i := 1; i < len(re); i++ {
		rr, ii, j := re[i], im[i], i
		for j > 0 && (re[j-1] > rr || (re[j-1] == rr && im[j-1] > ii)) {
			re[j], im[j] = re[j-1], im[j-1]
			j--
		}
		re[j], im[j] = rr, ii
	}
}
