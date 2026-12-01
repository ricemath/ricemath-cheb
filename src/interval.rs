//! The interval `[a, b]` of a series and the linear map between `[a, b]` and `[-1, 1]`.
//!
//! Design point C4 (`PLAN.md`). A series of this crate is a slice of Chebyshev coefficients
//! `c_0..c_{N-1}`; on an interval it is `p(t) = sum_k c_k T_k(x)` with `x = to_unit(t)`.

use crate::error::{Error, check_finite};
use crate::float::Float;

/// A closed interval `[a, b]` with `a < b`, both finite.
///
/// The map to `[-1, 1]` uses `mid = a/2 + b/2` and `half = b/2 - a/2` (no overflow for any
/// finite `a`, `b`): `from_unit(x) = mid + half x` and `to_unit(t) = (t - mid) / half`. Both
/// maps send the ends to the ends exactly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval<T> {
    a: T,
    b: T,
}

impl<T: Float> Interval<T> {
    /// The interval `[a, b]`.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] (name `"a"`): `a` is NaN or infinite.
    /// - [`Error::InvalidInput`] (name `"b"`): `b` is NaN or infinite, or `b <= a`, or
    ///   `b/2 - a/2` is 0 in the type (a width below the smallest subnormal step).
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(0.0_f64, 4.0).unwrap();
    /// assert_eq!(iv.from_unit(0.5), 3.0);
    /// assert_eq!(iv.to_unit(4.0), 1.0);
    /// assert!(Interval::new(1.0_f32, 1.0).is_err());
    /// ```
    pub fn new(a: T, b: T) -> Result<Self, Error> {
        check_finite("a", a)?;
        check_finite("b", b)?;
        if b <= a {
            return Err(Error::InvalidInput {
                name: "b",
                reason: "must be greater than a",
            });
        }
        if T::HALF * b - T::HALF * a <= T::ZERO {
            return Err(Error::InvalidInput {
                name: "b",
                reason: "the half width of the interval is 0 in this type",
            });
        }
        Ok(Self { a, b })
    }

    /// The interval `[-1, 1]`.
    #[must_use]
    pub fn unit() -> Self {
        Self {
            a: -T::ONE,
            b: T::ONE,
        }
    }

    /// The left end `a`.
    pub fn a(self) -> T {
        self.a
    }

    /// The right end `b`.
    pub fn b(self) -> T {
        self.b
    }

    /// The middle `a/2 + b/2`.
    pub fn mid(self) -> T {
        T::HALF * self.a + T::HALF * self.b
    }

    /// The half width `b/2 - a/2` (greater than 0).
    pub fn half_width(self) -> T {
        T::HALF * self.b - T::HALF * self.a
    }

    /// The point `mid + half x` of `[a, b]` for `x` in `[-1, 1]`; `-1` gives `a` and `1`
    /// gives `b` exactly. Other `x` are mapped by the same formula.
    pub fn from_unit(self, x: T) -> T {
        if x == -T::ONE {
            self.a
        } else if x == T::ONE {
            self.b
        } else {
            self.mid() + self.half_width() * x
        }
    }

    /// The point `(t - mid) / half` of `[-1, 1]` for `t` in `[a, b]`; `a` gives `-1` and `b`
    /// gives `1` exactly. Other `t` are mapped by the same formula.
    pub fn to_unit(self, t: T) -> T {
        if t == self.a {
            -T::ONE
        } else if t == self.b {
            T::ONE
        } else {
            (t - self.mid()) / self.half_width()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Interval;
    use crate::error::Error;

    #[test]
    fn maps_and_checks() {
        let iv = Interval::new(1000.0_f32, 1001.0).unwrap();
        assert_eq!(iv.from_unit(-1.0), 1000.0);
        assert_eq!(iv.from_unit(0.0), 1000.5);
        assert_eq!(iv.to_unit(1001.0), 1.0);
        assert_eq!(iv.half_width(), 0.5);
        let u = Interval::<f64>::unit();
        assert_eq!((u.a(), u.b(), u.mid()), (-1.0, 1.0, 0.0));
        let big = Interval::new(-f64::MAX, f64::MAX).unwrap();
        assert_eq!(big.from_unit(0.5), f64::MAX * 0.5);
        assert!(matches!(
            Interval::new(f64::NAN, 1.0),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            Interval::new(0.0_f64, f64::INFINITY),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            Interval::new(2.0_f64, 1.0),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        let tiny = f64::from_bits(1);
        assert!(matches!(
            Interval::new(0.0, tiny),
            Err(Error::InvalidInput { name: "b", .. })
        ));
    }
}
