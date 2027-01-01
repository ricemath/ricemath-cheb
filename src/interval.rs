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
/// maps send the ends to the ends in exact arithmetic.
/// Floating-point maps can round an endpoint when the midpoint or half width
/// is not representable. Use the stored ends when exact endpoint identity is needed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval<T> {
    a: T,
    b: T,
}

impl<T: Float> Interval<T> {
    /// Makes an interval from a left end and a right end. Use it when your function lives on a range other than -1 to 1.
    ///
    /// The interval `[a, b]`.
    ///
    /// # Usage
    ///
    /// Use this to set the domain of a series. Use [`Self::unit`] for `[-1, 1]`.
    /// Give finite ends in the same coordinate units, with `a < b` and a positive
    /// half width in the chosen type. Equal ends do not define an interval.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] (name `"a"`): `a` is NaN or infinite.
    /// - [`Error::InvalidInput`] (name `"b"`): `b` is NaN or infinite, or `b <= a`, or
    ///   `b/2 - a/2` is 0 in the type (a width below the smallest subnormal step).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(0.0_f64, 4.0).unwrap();
    /// assert_eq!(iv.from_unit(0.5), 3.0);
    /// assert_eq!(iv.to_unit(4.0), 1.0);
    /// assert!(Interval::new(1.0_f32, 1.0).is_err());
    /// ```
    ///
    /// # How it fits
    ///
    /// Call it once, then pass the result to [`from_fn`](fn@crate::from_fn), [`eval_series_on`](fn@crate::eval_series_on), [`derivative`](fn@crate::derivative) and the other functions that take an interval. Use [`Interval::unit`](fn@crate::Interval::unit) if your range is -1 to 1. Method: [interval](https://en.wikipedia.org/wiki/Interval_%28mathematics%29).
    ///
    /// # See also
    ///
    /// - [`Self::unit`] makes the unit interval without checks.
    /// - [`Self::from_unit`] maps a unit coordinate to this interval.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervalnew`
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

    /// Makes the interval from -1 to 1. Use it when your function already lives on that range.
    ///
    /// The interval `[-1, 1]`.
    ///
    /// # Usage
    ///
    /// Use this for a series whose domain is `[-1, 1]`. There are no inputs.
    /// Use [`Self::new`] for other finite ends. These coordinates are dimensionless;
    /// map them with [`Self::from_unit`] before use on a physical interval.
    ///
    /// # Units and precision
    ///
    /// Units: see the module doc and the arguments above; this item adds no unit of its own.
    /// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::<f64>::unit();
    /// assert_eq!((iv.a(), iv.b()), (-1.0, 1.0));
    /// ```
    ///
    /// # How it fits
    ///
    /// Use it with [`from_fn`](fn@crate::from_fn) or [`derivative`](fn@crate::derivative) when your function is already on -1 to 1. Use [`Interval::new`](fn@crate::Interval::new) for any other range. Method: [interval](https://en.wikipedia.org/wiki/Interval_%28mathematics%29).
    ///
    /// # See also
    ///
    /// - [`Self::new`] checks caller-supplied ends.
    /// - [`Self::to_unit`] converts an interval coordinate to a unit coordinate.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervalunit`
    #[must_use]
    pub fn unit() -> Self {
        Self {
            a: -T::ONE,
            b: T::ONE,
        }
    }

    /// Tells you the left end of an interval.
    ///
    /// The left end `a`.
    ///
    /// # Usage
    ///
    /// Use this to read the left end in the interval's coordinate units.
    /// Use [`Self::b`] for the right end. This takes no coordinate input;
    /// it does not return the unit coordinate `-1` unless the left end is `-1`.
    ///
    /// # Units and precision
    ///
    /// Units: see the module doc and the arguments above; this item adds no unit of its own.
    /// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(0.0_f64, 4.0).unwrap();
    /// assert_eq!(iv.a(), 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Pair it with [`Interval::b`](fn@crate::Interval::b) to read both ends of the range.
    ///
    /// # See also
    ///
    /// - [`Self::b`] returns the right end.
    /// - [`Self::mid`] returns the middle.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervala`
    pub fn a(self) -> T {
        self.a
    }

    /// Tells you the right end of an interval.
    ///
    /// The right end `b`.
    ///
    /// # Usage
    ///
    /// Use this to read the right end in the interval's coordinate units.
    /// Use [`Self::a`] for the left end. This takes no coordinate input;
    /// it does not return the unit coordinate `1` unless the right end is `1`.
    ///
    /// # Units and precision
    ///
    /// Units: see the module doc and the arguments above; this item adds no unit of its own.
    /// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(0.0_f64, 4.0).unwrap();
    /// assert_eq!(iv.b(), 4.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Pair it with [`Interval::a`](fn@crate::Interval::a) to read both ends of the range.
    ///
    /// # See also
    ///
    /// - [`Self::a`] returns the left end.
    /// - [`Self::mid`] returns the middle.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervalb`
    pub fn b(self) -> T {
        self.b
    }

    /// Tells you the middle of an interval.
    ///
    /// The middle `a/2 + b/2`.
    ///
    /// # Usage
    ///
    /// Use this to read the middle in the interval's coordinate units.
    /// Use [`Self::half_width`] for a distance instead. This takes no coordinate
    /// input. The middle is not generally `0` on a shifted interval.
    ///
    /// # Units and precision
    ///
    /// Units: see the module doc and the arguments above; this item adds no unit of its own.
    /// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(1000.0_f64, 1001.0).unwrap();
    /// assert_eq!(iv.mid(), 1000.5);
    /// ```
    ///
    /// # How it fits
    ///
    /// [`Interval::from_unit`](fn@crate::Interval::from_unit) and [`Interval::to_unit`](fn@crate::Interval::to_unit) use the middle and the [half width](fn@crate::Interval::half_width).
    ///
    /// # See also
    ///
    /// - [`Self::half_width`] returns half the distance between the ends.
    /// - [`Self::from_unit`] maps any unit coordinate, including `0`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervalmid`
    pub fn mid(self) -> T {
        T::HALF * self.a + T::HALF * self.b
    }

    /// Tells you half the length of an interval.
    ///
    /// The half width `b/2 - a/2` (greater than 0).
    ///
    /// # Usage
    ///
    /// Use this to scale a unit-coordinate distance to the interval's units.
    /// Use [`Self::mid`] for a position instead. This takes no coordinate input.
    /// The result is positive and is half the full width, not the full width.
    ///
    /// # Units and precision
    ///
    /// Units: see the module doc and the arguments above; this item adds no unit of its own.
    /// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(0.0_f64, 4.0).unwrap();
    /// assert_eq!(iv.half_width(), 2.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// See [`Interval::mid`](fn@crate::Interval::mid) for the centre of the range, and [`Interval::from_unit`](fn@crate::Interval::from_unit) for the map that uses both.
    ///
    /// # See also
    ///
    /// - [`Self::mid`] returns the middle used in the affine map.
    /// - [`Self::from_unit`] applies both scale and shift to a coordinate.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervalhalf_width`
    pub fn half_width(self) -> T {
        T::HALF * self.b - T::HALF * self.a
    }

    /// Moves a point from the range -1 to 1 onto your interval. Use it to find where a Chebyshev point lies on your own range.
    ///
    /// The point `mid + half x` of `[a, b]` for `x` in `[-1, 1]`; `-1` gives `a` and `1`
    /// gives `b` exactly. Other `x` are mapped by the same formula.
    ///
    /// # Usage
    ///
    /// Use this to map a dimensionless `x` in `[-1, 1]` to the interval's units.
    /// Use [`Self::to_unit`] for the reverse map. Outside inputs are accepted,
    /// but have no accuracy promise. Do not pass an interval coordinate as `x`.
    ///
    /// # Units and precision
    ///
    /// Units: see the module doc and the arguments above; this item adds no unit of its own.
    /// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(0.0_f64, 4.0).unwrap();
    /// assert_eq!(iv.from_unit(0.5), 3.0);
    /// assert_eq!(iv.from_unit(-1.0), iv.a());
    /// ```
    ///
    /// # How it fits
    ///
    /// Use it to turn the output of [`chebyshev_points_second`](fn@crate::chebyshev_points_second) into places on your own range. [`Interval::to_unit`](fn@crate::Interval::to_unit) is the reverse map.
    ///
    /// # See also
    ///
    /// - [`Self::to_unit`] maps in the reverse direction.
    /// - [`Self::mid`] is the image of the unit coordinate `0`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervalfrom_unit`
    pub fn from_unit(self, x: T) -> T {
        if x == -T::ONE {
            self.a
        } else if x == T::ONE {
            self.b
        } else {
            self.mid() + self.half_width() * x
        }
    }

    /// Moves a point from your interval onto the range -1 to 1. Use it before you read a series on the unit interval.
    ///
    /// The point `(t - mid) / half` of `[-1, 1]` for `t` in `[a, b]`; `a` gives `-1` and `b`
    /// gives `1` exactly. Other `t` are mapped by the same formula.
    ///
    /// # Usage
    ///
    /// Use this to map `t` in `[a, b]`, in the interval's coordinate units,
    /// to dimensionless `[-1, 1]`. Use [`Self::from_unit`] for the reverse map.
    /// Outside inputs are accepted, but have no accuracy promise.
    /// Do not pass a unit coordinate as `t` on a shifted interval.
    ///
    /// # Units and precision
    ///
    /// Units: see the module doc and the arguments above; this item adds no unit of its own.
    /// f32 rule: the routine runs in `T`. With `f32`, every step rounds to single precision, so the result has `f32` rounding error, not `f64` accuracy.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cheb::Interval;
    /// let iv = Interval::new(1000.0_f64, 1001.0).unwrap();
    /// assert_eq!(iv.to_unit(1000.5), 0.0);
    /// assert_eq!(iv.to_unit(1001.0), 1.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Use it before [`eval_series`](fn@crate::eval_series) or [`barycentric_eval`](fn@crate::barycentric_eval) when your point is on your own range. [`Interval::from_unit`](fn@crate::Interval::from_unit) is the reverse map.
    ///
    /// # See also
    ///
    /// - [`Self::from_unit`] maps in the reverse direction.
    /// - [`Self::half_width`] gives the scale used by this map.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#intervalto_unit`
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
