package cheb

// The float helpers use exact Abs and Copysign, as in libm. Sqrt is correctly rounded for
// float64 and float32. Exp, Sin, Cos, and Acos use Go math algorithms;
// float32 inputs are computed in float64 and rounded back. These functions
// need fixture tolerances for comparison with Rust libm, not equal bits.

import "math"

func abs[T Float](x T) T               { return T(math.Abs(float64(x))) }
func copysign[T Float](x, sign T) T    { return T(math.Copysign(float64(x), float64(sign))) }
func sqrt[T Float](x T) T              { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T               { return T(math.Exp(float64(x))) }
func sin[T Float](x T) T               { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T               { return T(math.Cos(float64(x))) }
func acos[T Float](x T) T              { return T(math.Acos(float64(x))) }
func fromF64[T Float](v float64) T     { return T(v) }
func fromUsize[T Float](n int) T       { return T(n) }
func toF64[T Float](x T) float64       { return float64(x) }
func isNaN[T Float](x T) bool          { return math.IsNaN(float64(x)) }
func isSignNegative[T Float](x T) bool { return math.Signbit(float64(x)) }
func isFinite[T Float](x T) bool       { return !isNaN(x) && !math.IsInf(float64(x), 0) }

func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}

func fmin[T Float](x, other T) T {
	if x <= other || isNaN(other) {
		return x
	}
	return other
}

func fmax[T Float](x, other T) T {
	if x >= other || isNaN(other) {
		return x
	}
	return other
}

func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

// notNaN returns v, or an error when a bad input or an overflow made it NaN.
func notNaN[T Float](name string, v T) (T, error) {
	if isNaN(v) {
		return 0, &InvalidInputError{Name: name, Reason: "the result is NaN: the inputs are too large"}
	}
	return v, nil
}

// noNaNIn returns an error when a value of a result slice is NaN.
func noNaNIn[T Float](name string, v []T) error {
	for _, x := range v {
		if isNaN(x) {
			return &InvalidInputError{Name: name, Reason: "the result has NaN: the inputs are too large"}
		}
	}
	return nil
}

func checkSlice(name string, length int) error {
	if length == 0 {
		return &EmptySliceError{Name: name}
	}
	if length > 4097 {
		return &TooLargeError{Name: name, Value: length, Max: 4097}
	}
	return nil
}

func checkValues[T Float](name string, values []T) error {
	if err := checkSlice(name, len(values)); err != nil {
		return err
	}
	for _, v := range values {
		if !isFinite(v) {
			return &InvalidInputError{Name: name, Reason: "every value must be finite"}
		}
	}
	return nil
}

func checkLen(name string, found, expected int) error {
	if found != expected {
		return &LengthMismatchError{Name: name, Expected: expected, Found: found}
	}
	return nil
}

func checkMinLen(name string, found, needed int) error {
	if found < needed {
		return &SliceTooShortError{Name: name, Needed: needed, Found: found}
	}
	return nil
}
