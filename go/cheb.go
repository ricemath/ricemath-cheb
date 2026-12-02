// Package cheb ports the Rust crate ricemath-cheb in this repository.
// It provides Chebyshev points, transforms, Clenshaw evaluation, interpolation,
// series construction, calculus, algebra, eigenvalues, and roots for float32 and
// float64. Series use caller-owned coefficient slices. On an interval [a, b],
// x = (t - mid) / half maps the input to [-1, 1]; coefficients multiply T_k(x).
package cheb

// Version is the version of the Rust crate that this module ports.
const Version = "0.1.0"

// Float is a floating-point type supported by the package.
type Float interface{ ~float32 | ~float64 }
