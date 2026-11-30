//! Eigenvalues of a real upper Hessenberg matrix (the solver of the colleague matrix).
//!
//! Status: planned. Row `HESSENBERG-QR-EIGENVALUES` writes this module and its test file
//! `tests/eigen.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn hessenberg_eigenvalues<T: Float>(h: &mut [T], n: usize, re: &mut [T], im: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/hessenberg_eigenvalues.yaml` | `hessenberg_eigenvalues` | `eigen.tsv` |
//!
//! Method: the Francis double-shift QR iteration with deflation on the `n x n` matrix `h` (row
//! major, overwritten; entries below the first subdiagonal are ignored), design point C11 of
//! `PLAN.md`. The eigenvalues go to `re`, `im`, sorted by real part, then imaginary part.
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller.
