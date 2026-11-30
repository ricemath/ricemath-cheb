//! Sum and product (truncated) of two series.
//!
//! Status: planned. Row `SUM-AND-PRODUCT-OF-SERIES` writes this module and its test file
//! `tests/algebra.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn series_add<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn series_multiply<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/algebra.yaml` | both routines | `algebra.tsv` |
//!
//! Method: `series_add` adds the coefficients (the shorter series padded with 0); `series_multiply`
//! writes the first `out.len()` coefficients of the exact product by `T_i T_j = (T_{i+j} +
//! T_{|i-j|}) / 2` (design point C10 of `PLAN.md`).
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller.
