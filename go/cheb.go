package cheb

// Version is the version of the Rust crate that this module ports.
const Version = "0.1.1"

// Float is a floating-point type supported by the package.
type Float interface{ ~float32 | ~float64 }
