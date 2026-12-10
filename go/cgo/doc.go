// Package chebcgo calls the Rust Chebyshev library through its C API.
// It covers float64 and float32 points, evaluation, transforms, barycentric
// interpolation, calculus, algebra, eigenvalues, roots, and construction.
// Functions use the interval and error types of package cheb. Float32 functions
// have the F32 suffix. Build the static library in target/release first;
// cgo and a C compiler are required.
// The pure Go package cheb is the default and supports all public routines.
// The C API does not expose BarycentricDerivative, BarycentricDerivativeFirst,
// DerivativeAt, DerivativeN, IntegralBetween, ClenshawCurtisWeights, FejerWeights,
// SeriesMultiplyX, SeriesFromMonomial, SeriesToMonomial, SeriesExtrema, SeriesQuotient,
// or SeriesCompose. Those routines remain in cheb only.
// Slices in one call must not overlap. Callbacks may call this package again.
//
// This package is for tests in a clone of the repository. Its files have the
// build tag ricemath_capi, so a build without the tag compiles an empty package.
// First build the C library: run cargo build --release for the capi crate, as
// tools/gate.sh does. Then run go test -tags ricemath_capi ./cgo/... in go/.
// It does not work from the module cache.
package chebcgo
