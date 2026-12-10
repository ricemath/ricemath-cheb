// Package cheb is a pure Go port of the Rust crate ricemath-cheb.
// It calculates with Chebyshev series on an interval [a, b]:
// Chebyshev points, coefficients from function values, Clenshaw evaluation,
// barycentric interpolation, adaptive and fixed construction, derivatives,
// integrals, series sum, product, quotient and composition, and real roots.
//
// The package uses the Go standard library only. It needs no cgo and no other module.
//
// # Series
//
// A series is a slice c with p(t) = sum c[k] T_k(x).
// On an interval [a, b], x = (t - mid) / half maps t to [-1, 1].
// The caller owns every slice. A function writes its result into a slice
// that the caller gives.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. Each function accepts
// float32, float64, and defined types with either underlying type.
// [Interval] is a closed interval. Make one with [NewInterval] or [IntervalUnit].
// [Version] is the version of the Rust crate that this module ports.
//
// # Errors
//
// Each function returns an error, with nil on success. Check it before
// you use a result. Test the kind with errors.Is and one of the sentinels,
// for example [ErrEmptySlice]. Read the fields with errors.As and a pointer
// type, for example *[EmptySliceError]. There is no global error state.
//
// # Examples
//
// The checked examples are in example_test.go. See also
// https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/go.md.
package cheb
