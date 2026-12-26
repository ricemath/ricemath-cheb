package cheb

import "math"

// MaxDegree is the largest degree that Minimax accepts: 50.
const MaxDegree = 50

const (
	remezGridPerPoint = 16
	remezGoldenSteps  = 36
	remezRoundingUnit = 16
)

// MinimaxOptions holds the options of Minimax and MinimaxWeighted.
// Tol is finite and greater than 0: the loop stops when the largest error is at most
// (1 + Tol) |E|. MaxIter is 1 or more: the largest number of exchange steps.
type MinimaxOptions[T Float] struct {
	Tol     T
	MaxIter int
}

// DefaultMinimaxOptions returns Tol = 1e-3 and MaxIter = 60.
func DefaultMinimaxOptions[T Float]() MinimaxOptions[T] {
	return MinimaxOptions[T]{Tol: fromF64[T](1e-3), MaxIter: 60}
}

// MinimaxStatus says why the loop of Minimax stopped.
type MinimaxStatus int

const (
	// MinimaxConverged means the largest error is at most (1 + Tol) |E|.
	MinimaxConverged MinimaxStatus = iota
	// MinimaxRoundingLimit means |E| is at the rounding level of w f.
	MinimaxRoundingLimit
)

// MinimaxResult is the result of Minimax and MinimaxWeighted.
// LevelledError is |E|, a lower bound of the best error. MaxError is the largest measured
// |w (p - f)|, an upper bound. Both are in the units of w f.
type MinimaxResult[T Float] struct {
	LevelledError T
	MaxError      T
	Iterations    int
	Status        MinimaxStatus
}

// MinimaxWorkLen returns the work length that Minimax needs for degree: 7 (degree + 2) + 2.
// It returns TooLargeError (name "degree") for degree above MaxDegree or below 0.
func MinimaxWorkLen(degree int) (int, error) {
	if err := checkRemezDegree(degree); err != nil {
		return 0, err
	}
	return 7*(degree+2) + 2, nil
}

func checkRemezDegree(degree int) error {
	if degree > MaxDegree {
		return &TooLargeError{Name: "degree", Value: degree, Max: MaxDegree}
	}
	if degree < 0 {
		return &InvalidInputError{Name: "degree", Reason: "must be 0 or more"}
	}
	return nil
}

func remezAlt[T Float](i int) T {
	if i%2 == 0 {
		return 1
	}
	return -1
}

func remezGridX[T Float](k, g int) T {
	if k == 0 {
		return -1
	}
	if k == g {
		return 1
	}
	return -cos(fromF64[T](math.Pi) * fromUsize[T](k) / fromUsize[T](g))
}

type remezCtx[T Float] struct {
	iv                       Interval[T]
	n                        int
	f, w                     func(T) T
	x, fv, wv, bw, y, cx, ce []T
	maxSeen                  T
}

func (c *remezCtx[T]) sample(x T) (fx, wx T, err error) {
	t := c.iv.FromUnit(x)
	fx = c.f(t)
	if err := checkFinite("f", fx); err != nil {
		return 0, 0, err
	}
	wx = c.w(t)
	if !isFinite(wx) || wx <= 0 {
		return 0, 0, &InvalidInputError{Name: "w", Reason: "must be finite and greater than 0"}
	}
	return fx, wx, nil
}

func (c *remezCtx[T]) sampleNodes() error {
	for i := 0; i < c.n+2; i++ {
		fx, wx, err := c.sample(c.x[i])
		if err != nil {
			return err
		}
		c.fv[i], c.wv[i] = fx, wx
	}
	return nil
}

func (c *remezCtx[T]) solve() (T, error) {
	m := c.n + 2
	for i := 0; i < m; i++ {
		prod := T(1)
		for j := 0; j < m; j++ {
			if j != i {
				prod *= 2 * (c.x[i] - c.x[j])
			}
		}
		c.bw[i] = 1 / prod
	}
	var num, den T
	for i := 0; i < m; i++ {
		num += c.bw[i] * c.fv[i]
		den += remezAlt[T](i) * c.bw[i] / c.wv[i]
	}
	e := num / den
	if !isFinite(e) {
		return 0, &NoConvergenceError{Reason: "the reference system is singular"}
	}
	for i := 0; i <= c.n; i++ {
		c.y[i] = c.fv[i] - remezAlt[T](i)*e/c.wv[i]
	}
	return e, nil
}

func (c *remezCtx[T]) pAt(x T) T {
	last := c.x[c.n+1]
	var num, den T
	for i := 0; i <= c.n; i++ {
		d := x - c.x[i]
		if d == 0 {
			return c.y[i]
		}
		term := c.bw[i] * 2 * (c.x[i] - last) / d
		num += term * c.y[i]
		den += term
	}
	return num / den
}

func (c *remezCtx[T]) errorAt(x T) (T, error) {
	fx, wx, err := c.sample(x)
	if err != nil {
		return 0, err
	}
	return wx * (c.pAt(x) - fx), nil
}

func (c *remezCtx[T]) refine(lo, hi, s T) (x, e T, err error) {
	r := fromF64[T](0.6180339887498949)
	cc := hi - r*(hi-lo)
	d := lo + r*(hi-lo)
	ec, err := c.errorAt(cc)
	if err != nil {
		return 0, 0, err
	}
	ed, err := c.errorAt(d)
	if err != nil {
		return 0, 0, err
	}
	for step := 0; step < remezGoldenSteps; step++ {
		if s*ec > s*ed {
			hi, d, ed = d, cc, ec
			cc = hi - r*(hi-lo)
			if ec, err = c.errorAt(cc); err != nil {
				return 0, 0, err
			}
		} else {
			lo, cc, ec = cc, d, ed
			d = lo + r*(hi-lo)
			if ed, err = c.errorAt(d); err != nil {
				return 0, 0, err
			}
		}
	}
	if s*ec > s*ed {
		return cc, ec, nil
	}
	return d, ed, nil
}

func (c *remezCtx[T]) push(count *int, x, e T) {
	m := c.n + 2
	if abs(e) > c.maxSeen {
		c.maxSeen = abs(e)
	}
	if *count > 0 {
		last := c.ce[*count-1]
		if isSignNegative(last) == isSignNegative(e) {
			if abs(e) > abs(last) {
				c.cx[*count-1] = x
				c.ce[*count-1] = e
			}
			return
		}
	}
	c.cx[*count] = x
	c.ce[*count] = e
	*count++
	if *count > m {
		if abs(c.ce[0]) < abs(c.ce[m]) {
			for i := 0; i < m; i++ {
				c.cx[i] = c.cx[i+1]
				c.ce[i] = c.ce[i+1]
			}
		}
		*count = m
	}
}

func (c *remezCtx[T]) finishRun(count *int, k, g int, e T) error {
	x := remezGridX[T](k, g)
	if k == 0 || k == g {
		c.push(count, x, e)
		return nil
	}
	s := T(1)
	if isSignNegative(e) {
		s = -1
	}
	xr, er, err := c.refine(remezGridX[T](k-1, g), remezGridX[T](k+1, g), s)
	if err != nil {
		return err
	}
	if isSignNegative(er) == isSignNegative(e) && abs(er) > abs(e) {
		c.push(count, xr, er)
	} else {
		c.push(count, x, e)
	}
	return nil
}

func (c *remezCtx[T]) writeCoeffs(coeffs []T) error {
	degree := c.n
	for j := 0; j <= degree; j++ {
		c.ce[j] = c.pAt(pointSecond[T](j, degree+1))
	}
	return ValuesToCoeffs(c.ce[:degree+1], coeffs)
}

func (c *remezCtx[T]) search() (int, error) {
	g := remezGridPerPoint * (c.n + 2)
	count := 0
	c.maxSeen = 0
	have := false
	var bk int
	var be T
	for k := 0; k <= g; k++ {
		e, err := c.errorAt(remezGridX[T](k, g))
		if err != nil {
			return 0, err
		}
		switch {
		case !have:
			bk, be, have = k, e, true
		case isSignNegative(be) == isSignNegative(e):
			if abs(e) > abs(be) {
				bk, be = k, e
			}
		default:
			if err := c.finishRun(&count, bk, g, be); err != nil {
				return 0, err
			}
			bk, be = k, e
		}
	}
	if have {
		if err := c.finishRun(&count, bk, g, be); err != nil {
			return 0, err
		}
	}
	return count, nil
}

func checkMinimaxOptions[T Float](o MinimaxOptions[T]) error {
	if err := checkFinite("tol", o.Tol); err != nil {
		return err
	}
	if o.Tol <= 0 {
		return &InvalidInputError{Name: "tol", Reason: "must be greater than 0"}
	}
	if o.MaxIter <= 0 {
		return &InvalidInputError{Name: "max_iter", Reason: "must be 1 or more"}
	}
	return nil
}

func newRemezCtx[T Float](f, w func(T) T, iv Interval[T], degree int, work []T) *remezCtx[T] {
	m := degree + 2
	c := &remezCtx[T]{iv: iv, n: degree, f: f, w: w}
	c.x, c.fv, c.wv, c.bw, c.y = work[:m], work[m:2*m], work[2*m:3*m], work[3*m:4*m], work[4*m:5*m]
	c.cx, c.ce = work[5*m:6*m+1], work[6*m+1:7*m+2]
	for i := 0; i < m; i++ {
		switch i {
		case 0:
			c.x[i] = -1
		case m - 1:
			c.x[i] = 1
		default:
			c.x[i] = -cos(fromF64[T](math.Pi) * fromUsize[T](i) / fromUsize[T](m-1))
		}
	}
	return c
}

// status decides whether the iteration has finished and with which status.
func (c *remezCtx[T]) status(found int, e, maxError, tol T) (MinimaxStatus, bool) {
	var scale T
	for i := range c.wv[:c.n+2] {
		scale = fmax(scale, abs(c.wv[i]*c.fv[i]))
	}
	level := fromUsize[T](remezRoundingUnit) * epsilon[T]() * scale
	switch {
	case found == c.n+2 && maxError <= (1+tol)*e+level:
		return MinimaxConverged, true
	case maxError <= 4*level:
		return MinimaxRoundingLimit, true
	default:
		return 0, false
	}
}

func remezRun[T Float](f, w func(T) T, iv Interval[T], degree int, o MinimaxOptions[T], coeffs, work []T) (MinimaxResult[T], error) {
	var none MinimaxResult[T]
	if err := checkMinimaxOptions(o); err != nil {
		return none, err
	}
	if err := checkLen("coeffs", len(coeffs), degree+1); err != nil {
		return none, err
	}
	need, err := MinimaxWorkLen(degree)
	if err != nil {
		return none, err
	}
	if err := checkMinLen("work", len(work), need); err != nil {
		return none, err
	}
	m := degree + 2
	c := newRemezCtx(f, w, iv, degree, work)
	for iteration := 1; iteration <= o.MaxIter; iteration++ {
		if err := c.sampleNodes(); err != nil {
			return none, err
		}
		e0, err := c.solve()
		if err != nil {
			return none, err
		}
		e := abs(e0)
		found, err := c.search()
		if err != nil {
			return none, err
		}
		maxError := fmax(c.maxSeen, e)
		status, done := c.status(found, e, maxError, o.Tol)
		if done {
			if err := c.writeCoeffs(coeffs); err != nil {
				return none, err
			}
			return MinimaxResult[T]{LevelledError: e, MaxError: maxError, Iterations: iteration, Status: status}, nil
		}
		if found < m {
			return none, &NoConvergenceError{Reason: "fewer than degree + 2 alternating extreme points found"}
		}
		copy(c.x, c.cx[:m])
	}
	return none, &NoConvergenceError{Reason: "iteration limit reached"}
}

// Minimax finds the polynomial of the given degree with the smallest largest error for f on
// [a, b]. It writes the Chebyshev coefficients (p(t) = sum c_k T_k(x), x = (t - mid) / half)
// into coeffs (length degree + 1). work needs MinimaxWorkLen(degree) values.
// Units: the errors are in the units of f. f must be continuous on [a, b].
// Errors: TooLargeError (degree), InvalidInputError (a, b, tol, max_iter, f),
// LengthMismatchError (coeffs), SliceTooShortError (work), NoConvergenceError.
// An error leaves coeffs unchanged.
func Minimax[T Float](f func(T) T, a, b T, degree int, options MinimaxOptions[T], coeffs, work []T) (MinimaxResult[T], error) {
	if err := checkRemezDegree(degree); err != nil {
		return MinimaxResult[T]{}, err
	}
	iv, err := NewInterval(a, b)
	if err != nil {
		return MinimaxResult[T]{}, err
	}
	return remezRun(f, func(T) T { return 1 }, iv, degree, options, coeffs, work)
}

// MinimaxWeighted is Minimax for the weighted error w(t) (p(t) - f(t)). The weight must be
// finite and greater than 0 at each t that the routine tries; w = 1 / |f| gives the relative
// error. It returns InvalidInputError (name "w") for a bad weight.
func MinimaxWeighted[T Float](f, w func(T) T, interval Interval[T], degree int, options MinimaxOptions[T], coeffs, work []T) (MinimaxResult[T], error) {
	if err := checkRemezDegree(degree); err != nil {
		return MinimaxResult[T]{}, err
	}
	return remezRun(f, w, interval, degree, options, coeffs, work)
}
