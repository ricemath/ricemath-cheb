// Package cheb ports the Rust crate ricemath-cheb in this repository.
// It covers the src/lib.rs units: points, transforms, evaluation, interpolation,
// construction, calculus, algebra, eigenvalues, and roots. Series use caller-owned
// float32 or float64 slices. On an interval [a, b],
// x = (t - mid) / half maps the input to [-1, 1]; coefficients multiply T_k(x).
package cheb

// Version is the version of the Rust crate that this module ports.
const Version = "0.1.0"

// Float is a floating-point type supported by the package.
type Float interface{ ~float32 | ~float64 }
