//! Barycentric interpolation on Chebyshev points of the first and second kind (on `[-1, 1]`).
//!
//! Status: planned. Row `BARYCENTRIC-INTERPOLATION` writes this module and its test file
//! `tests/barycentric.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn barycentric_weights_second<T: Float>(out: &mut [T]) -> Result<(), Error>
//! pub fn barycentric_weights_first<T: Float>(out: &mut [T]) -> Result<(), Error>
//! pub fn barycentric_eval<T: Float>(values: &[T], x: T) -> Result<T, Error>
//! pub fn barycentric_eval_first<T: Float>(values: &[T], x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/barycentric.yaml` | the four routines | `interp.tsv`, `points.tsv` column `w` |
//!
//! Method: the second (true) barycentric formula `p(x) = sum_j (w_j f_j / (x - x_j)) / sum_j
//! (w_j / (x - x_j))` with the closed-form weights of the spec; `x` equal to a point `x_j` (the
//! points of `crate::points`) gives `f_j`. `values.len()` is the number of points.
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller.
