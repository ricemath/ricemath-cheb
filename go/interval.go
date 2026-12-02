package cheb

// Interval is a closed interval [a, b] in caller coordinate units.
// NewInterval checks finite ends, a < b, and half = b/2 - a/2 > 0.
// Its zero value is not a valid interval. Use NewInterval or IntervalUnit.
type Interval[T Float] struct{ a, b T }

// NewInterval makes [a, b] in the coordinate units of its ends.
// It returns InvalidInputError for nonfinite a, then nonfinite b, then
// b <= a, then half = b/2 - a/2 <= 0, in that order.
func NewInterval[T Float](a, b T) (Interval[T], error) {
	if err := checkFinite("a", a); err != nil {
		return Interval[T]{}, err
	}
	if err := checkFinite("b", b); err != nil {
		return Interval[T]{}, err
	}
	if b <= a {
		return Interval[T]{}, &InvalidInputError{Name: "b", Reason: "must be greater than a"}
	}
	if T(T(0.5)*b)-T(T(0.5)*a) <= 0 {
		return Interval[T]{}, &InvalidInputError{Name: "b", Reason: "the half width of the interval is 0 in this type"}
	}
	return Interval[T]{a: a, b: b}, nil
}

// IntervalUnit makes the dimensionless interval [-1, 1]. It has no errors.
func IntervalUnit[T Float]() Interval[T] { return Interval[T]{a: -1, b: 1} }

// A returns the left end a in interval coordinate units. It has no errors.
func (iv Interval[T]) A() T { return iv.a }

// B returns the right end b in interval coordinate units. It has no errors.
func (iv Interval[T]) B() T { return iv.b }

// Mid returns a/2 + b/2 in interval coordinate units. It has no errors.
func (iv Interval[T]) Mid() T { return T(T(0.5)*iv.a) + T(T(0.5)*iv.b) }

// HalfWidth returns b/2 - a/2 in interval coordinate units. It has no errors.
func (iv Interval[T]) HalfWidth() T { return T(T(0.5)*iv.b) - T(T(0.5)*iv.a) }

// FromUnit returns mid + half*x in interval coordinate units for dimensionless x.
// It maps -1 to a and 1 to b exactly. It also maps inputs outside [-1, 1],
// including nonfinite inputs, without errors.
func (iv Interval[T]) FromUnit(x T) T {
	if x == -1 {
		return iv.a
	}
	if x == 1 {
		return iv.b
	}
	return iv.Mid() + T(iv.HalfWidth()*x)
}

// ToUnit returns dimensionless (t - mid)/half for t in interval coordinate units.
// It maps a to -1 and b to 1 exactly. It also maps inputs outside [a, b],
// including nonfinite inputs, without errors.
func (iv Interval[T]) ToUnit(t T) T {
	if t == iv.a {
		return -1
	}
	if t == iv.b {
		return 1
	}
	return (t - iv.Mid()) / iv.HalfWidth()
}
