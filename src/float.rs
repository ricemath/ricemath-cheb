//! The float trait of the crate: the operations that the routines need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `exp`, `sin`, `cos`,
//! `acos`) goes through the crate `libm`, so a routine gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the routines accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 0.5.
    const HALF: Self;
    /// The value nearest to pi.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `n` (exact for `n <= 2^24`, so for every index product `j k` of a
    /// slice of at most [`crate::MAX_LEN`] entries).
    #[must_use]
    fn from_usize(n: usize) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The value with the sign of `sign`.
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The larger of two values (NaN is ignored).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The smaller of two values (NaN is ignored).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The arc cosine, in `[0, pi]` (libm).
    #[must_use]
    fn acos(self) -> Self;
    /// True for NaN.
    #[must_use]
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
    /// True when the sign bit is set (also for -0.0 and a negative NaN).
    #[must_use]
    fn is_sign_negative(self) -> bool;
}

/// Shift right with round-to-nearest, ties-to-even. The shift is at most 53.
#[inline]
fn round_significand(value: u64, shift: u32) -> u64 {
    if shift == 0 {
        return value;
    }
    let high = value >> shift;
    let low = value & ((1_u64 << shift) - 1);
    let half = 1_u64 << (shift - 1);
    high + u64::from(low > half || (low == half && high & 1 != 0))
}

/// Rounds to `f32` from the binary64 sign, exponent, and significand.
#[inline]
fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    // Each checked conversion is bounded by its mask or shift.
    let sign = u32::try_from(bits >> 32).unwrap_or_default() & 0x8000_0000;
    let exponent = u32::try_from((bits >> 52) & 0x7ff).unwrap_or_default();
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    // Binary64 exponent fields 873, 897, and 1150 mean -150, -126, and 127.
    // They bound binary32 half-underflow, normal values, and finite values.
    let magnitude = if exponent == 0x7ff {
        let payload = u32::try_from(fraction >> 29).unwrap_or_default();
        0x7f80_0000 | payload | if fraction == 0 { 0 } else { 0x0040_0000 }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent < 873 {
        0
    } else {
        // A normal binary32 value drops 29 bits. Subnormals drop more.
        let shift = 29 + 897_u32.saturating_sub(exponent);
        let significand = round_significand(fraction | (1_u64 << 52), shift);
        let rounded = u32::try_from(significand).unwrap_or_default();
        // Addition carries a rounded significand into the next exponent.
        (exponent.saturating_sub(897) << 23) + rounded
    };
    f32::from_bits(sign | magnitude)
}

/// Encode a count directly, so binary32 counts have no double rounding.
#[inline]
fn usize_to_ieee(n: usize, precision: u32, bias: u32) -> u64 {
    if n == 0 {
        return 0;
    }
    let width = usize::BITS - n.leading_zeros();
    // Every supported pointer width is at most 64 bits.
    let value = u64::try_from(n).unwrap_or_default();
    let significand = round_significand(value, width.saturating_sub(precision))
        << precision.saturating_sub(width);
    (u64::from(width + bias - 2) << (precision - 1)) + significand
}

/// The identity: `from_f64` for `f64` is exact.
#[inline]
fn f64_to_f64(v: f64) -> f64 {
    v
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $pi:expr, $copysign:path, $sqrt:path, $exp:path, $sin:path, $cos:path,
     $acos:path, $from_f64:path, $bias:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const INFINITY: Self = <$t>::INFINITY;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from_f64(v)
            }
            #[inline]
            fn from_usize(n: usize) -> Self {
                let bits = usize_to_ieee(n, Self::MANTISSA_DIGITS, $bias);
                // The encoded value fits the bit width of this float type.
                Self::from_bits(<$bits>::try_from(bits).unwrap_or_default())
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn copysign(self, sign: Self) -> Self {
                $copysign(self, sign)
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self >= other || other.is_nan() {
                    self
                } else {
                    other
                }
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self <= other || other.is_nan() {
                    self
                } else {
                    other
                }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn acos(self) -> Self {
                $acos(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn is_sign_negative(self) -> bool {
                <$t>::is_sign_negative(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    core::f32::consts::PI,
    libm::copysignf,
    libm::sqrtf,
    libm::expf,
    libm::sinf,
    libm::cosf,
    libm::acosf,
    f64_to_f32,
    127
);
impl_float!(
    f64,
    u64,
    core::f64::consts::PI,
    libm::copysign,
    libm::sqrt,
    libm::exp,
    libm::sin,
    libm::cos,
    libm::acos,
    f64_to_f64,
    1023
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::acos(1.0_f64), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::copysign(2.0_f32, -0.0), -2.0);
    }

    #[test]
    fn conversions_flags_and_order() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f32 as Float>::from_usize(1 << 24), 16_777_216.0);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert!(Float::is_sign_negative(-0.0_f64));
        assert_eq!(Float::max(1.0_f64, f64::NAN), 1.0);
        assert_eq!(Float::min(f32::NAN, 2.0), 2.0);
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
    }
}
