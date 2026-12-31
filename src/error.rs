//! The error type of every routine, the length limits, and the shared input checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal: a routine calls them first, in
//! the order of its arguments, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// The largest slice length that a routine accepts (points, values, coefficients, outputs):
/// `4097 = 2^12 + 1`. The transforms of release 0.1 are direct `O(n^2)` sums, and every index
/// product `j k` below this limit is exact in `f32`.
pub const MAX_LEN: usize = 4097;

/// The largest matrix order of `hessenberg_eigenvalues` and the largest degree of `roots`:
/// `256`. The work space of a matrix of this order is `65536` values.
pub const MAX_ORDER: usize = 256;

/// Why a routine gave no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain, or a slice holds a value
    /// that is not valid, or the function of the caller returned a value that is not finite
    /// (name `"f"`).
    InvalidInput {
        /// The name of the input (`"x"`, `"t"`, `"a"`, `"b"`, `"tol"`, `"values"`,
        /// `"coeffs"`, `"f"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// A slice length or a matrix order is above its limit ([`MAX_LEN`] or [`MAX_ORDER`]).
    TooLarge {
        /// The name of the input (`"values"`, `"coeffs"`, `"out"`, `"n"`, ...).
        name: &'static str,
        /// The value given.
        value: usize,
        /// The largest value accepted.
        max: usize,
    },
    /// The length of a slice does not agree with the length that the other inputs set.
    LengthMismatch {
        /// The name of the slice with the wrong length.
        name: &'static str,
        /// The length that it must have.
        expected: usize,
        /// The length that it has.
        found: usize,
    },
    /// A slice is shorter than the routine needs (a work slice, or an output with a minimum).
    SliceTooShort {
        /// The name of the slice.
        name: &'static str,
        /// The smallest length accepted.
        needed: usize,
        /// The length that it has.
        found: usize,
    },
    /// A slice has length 0.
    EmptySlice {
        /// The name of the slice.
        name: &'static str,
    },
    /// An iteration did not meet its stop rule within its limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::TooLarge { name, value, max } => {
                write!(f, "{name} = {value} is above the limit {max}")
            }
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(
                f,
                "slice {name} has length {found}, it must have length {expected}"
            ),
            Self::SliceTooShort {
                name,
                needed,
                found,
            } => write!(
                f,
                "slice {name} has length {found}, it must have length {needed} or more"
            ),
            Self::EmptySlice { name } => write!(f, "slice {name} is empty"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite (not NaN, not infinite).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Returns `v`, or an error when an overflow or a bad input made it NaN.
pub(crate) fn not_nan<T: Float>(name: &'static str, v: T) -> Result<T, Error> {
    if v.is_nan() {
        Err(Error::InvalidInput {
            name,
            reason: "the result is NaN: the inputs are too large",
        })
    } else {
        Ok(v)
    }
}

/// Checks that no value of a result slice is NaN.
pub(crate) fn no_nan_in<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.iter().any(|x| x.is_nan()) {
        Err(Error::InvalidInput {
            name,
            reason: "the result has NaN: the inputs are too large",
        })
    } else {
        Ok(())
    }
}

/// Checks that a slice is not empty and that its length is at most [`MAX_LEN`].
pub(crate) fn check_slice(name: &'static str, len: usize) -> Result<(), Error> {
    if len == 0 {
        return Err(Error::EmptySlice { name });
    }
    if len > MAX_LEN {
        return Err(Error::TooLarge {
            name,
            value: len,
            max: MAX_LEN,
        });
    }
    Ok(())
}

/// Checks [`check_slice`] and that every value of the slice is finite.
pub(crate) fn check_values<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    check_slice(name, v.len())?;
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "every value must be finite",
        })
    }
}

/// Checks that slice `name` has length `expected`.
pub(crate) fn check_len(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found == expected {
        Ok(())
    } else {
        Err(Error::LengthMismatch {
            name,
            expected,
            found,
        })
    }
}

/// Checks that slice `name` has at least `needed` entries.
// Used by the routines with a work slice that the rows write (design point C3 of `PLAN.md`).
pub(crate) fn check_min_len(name: &'static str, found: usize, needed: usize) -> Result<(), Error> {
    if found >= needed {
        Ok(())
    } else {
        Err(Error::SliceTooShort {
            name,
            needed,
            found,
        })
    }
}

/// Reads `s[i]`, or the error [`Error::SliceTooShort`] with name `name` if `i` is out of range.
pub(crate) fn at<T: Copy>(name: &'static str, s: &[T], i: usize) -> Result<T, Error> {
    s.get(i).copied().ok_or(Error::SliceTooShort {
        name,
        needed: i.saturating_add(1),
        found: s.len(),
    })
}

/// Borrows `s[i]` for writing, or the error [`Error::SliceTooShort`] if `i` is out of range.
pub(crate) fn at_mut<'a, T>(
    name: &'static str,
    s: &'a mut [T],
    i: usize,
) -> Result<&'a mut T, Error> {
    let found = s.len();
    s.get_mut(i).ok_or(Error::SliceTooShort {
        name,
        needed: i.saturating_add(1),
        found,
    })
}

/// Borrows `s[..n]`, or the error [`Error::SliceTooShort`] if `s` has fewer than `n` entries.
pub(crate) fn prefix<'a, T>(name: &'static str, s: &'a [T], n: usize) -> Result<&'a [T], Error> {
    s.get(..n).ok_or(Error::SliceTooShort {
        name,
        needed: n,
        found: s.len(),
    })
}

/// Borrows `s[..n]` for writing, or the error [`Error::SliceTooShort`] if `s` is too short.
pub(crate) fn prefix_mut<'a, T>(
    name: &'static str,
    s: &'a mut [T],
    n: usize,
) -> Result<&'a mut [T], Error> {
    let found = s.len();
    s.get_mut(..n).ok_or(Error::SliceTooShort {
        name,
        needed: n,
        found,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        Error, MAX_LEN, at, at_mut, check_finite, check_len, check_min_len, check_slice,
        check_values, prefix, prefix_mut,
    };

    #[test]
    fn checked_access() {
        let mut s = [1.0_f64, 2.0, 3.0];
        let short = Error::SliceTooShort {
            name: "s",
            needed: 4,
            found: 3,
        };
        assert_eq!(at("s", &s, 2), Ok(3.0));
        assert_eq!(at("s", &s, 3), Err(short));
        assert!(at("s", &s, usize::MAX).is_err());
        assert_eq!(at_mut("s", &mut s, 3).err(), Some(short));
        *at_mut("s", &mut s, 0).unwrap() = 9.0;
        assert_eq!(prefix("s", &s, 2), Ok(&[9.0, 2.0][..]));
        assert_eq!(prefix("s", &s, 4), Err(short));
        assert_eq!(prefix_mut("s", &mut s, 4).err(), Some(short));
        assert_eq!(prefix_mut("s", &mut s, 3).map(|p| p.len()), Ok(3));
    }

    #[test]
    fn checks() {
        assert_eq!(check_finite("x", 0.5_f32), Ok(()));
        assert!(check_finite("x", f64::NAN).is_err());
        assert!(check_finite("x", f64::NEG_INFINITY).is_err());
        assert_eq!(
            check_slice("out", 0),
            Err(Error::EmptySlice { name: "out" })
        );
        assert_eq!(check_slice("out", MAX_LEN), Ok(()));
        assert!(matches!(
            check_slice("out", MAX_LEN + 1),
            Err(Error::TooLarge { name: "out", .. })
        ));
        assert_eq!(check_values("v", &[1.0_f64, -2.0]), Ok(()));
        assert!(matches!(
            check_values("v", &[1.0_f32, f32::NAN]),
            Err(Error::InvalidInput { name: "v", .. })
        ));
        assert_eq!(
            check_len("coeffs", 3, 4),
            Err(Error::LengthMismatch {
                name: "coeffs",
                expected: 4,
                found: 3
            })
        );
        assert_eq!(check_min_len("work", 4, 4), Ok(()));
        assert_eq!(
            check_min_len("work", 3, 4),
            Err(Error::SliceTooShort {
                name: "work",
                needed: 4,
                found: 3
            })
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e = Error::TooLarge {
            name: "n",
            value: 9,
            max: 8,
        };
        assert_eq!(e.to_string(), "n = 9 is above the limit 8");
        assert_eq!(
            Error::EmptySlice { name: "out" }.to_string(),
            "slice out is empty"
        );
        assert_eq!(
            Error::SliceTooShort {
                name: "work",
                needed: 4,
                found: 3
            }
            .to_string(),
            "slice work has length 3, it must have length 4 or more"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
