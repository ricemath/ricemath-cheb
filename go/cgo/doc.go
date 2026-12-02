// Package chebcgo calls the Rust Chebyshev library through its C API.
// It covers float64 and float32 points, evaluation, transforms, barycentric
// interpolation, calculus, algebra, eigenvalues, roots, and construction.
// Functions use the interval and error types of package cheb. Float32 functions
// have the F32 suffix. Build the static library in target/release first;
// cgo and a C compiler are required. With cgo disabled, only this doc is built.
// The pure Go package cheb is the default and supports all public routines.
// The C API does not expose BarycentricDerivative, BarycentricDerivativeFirst,
// DerivativeAt, DerivativeN, IntegralBetween, ClenshawCurtisWeights, FejerWeights,
// SeriesMultiplyX, SeriesFromMonomial, SeriesToMonomial, SeriesExtrema, SeriesQuotient,
// or SeriesCompose. Those routines remain in cheb only.
// Slices in one call must not overlap. Callbacks may call this package again.
// A callback panic is raised again after the C call returns.
package chebcgo
