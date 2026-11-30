//! Adaptive construction of a series from a function: double the size until the tail is small.
//!
//! Status: planned. Row `ADAPTIVE-CONSTRUCTION-WITH-CHOPPING-RULE` writes this module and its test file
//! `tests/adaptive.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn from_fn_adaptive<T: Float, F: FnMut(T) -> T>(f: F, interval: Interval<T>, tol: T, coeffs: &mut [T], work: &mut [T]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/from_fn_adaptive.yaml` | `from_fn_adaptive` | `adaptive.tsv` |
//!
//! Method: the size rule, the stop rule and the chopping rule of design point C8 of `PLAN.md`
//! (sizes 17, 33, 65, ...; resolved when the upper half of the coefficients is below the
//! threshold at two sizes in a row; the length `L` is returned).
//!
//! Each routine checks its inputs first (design point C3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller.
