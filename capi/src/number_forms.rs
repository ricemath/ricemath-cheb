//! Checked exact inputs. Caller storage holds converted arrays.
use super::{Boundary, Error, Failure, RmChebSlice, RmChebSliceMut, size_of, write};
use ricemath_cheb::ExactNumber;

/// A signed ratio. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmRatio {
    /// The signed numerator.
    pub num: i64,
    /// The signed denominator.
    pub den: i64,
}

pub(super) trait Input: Copy {
    fn real(self) -> Option<f64>;
}
impl Input for i64 {
    fn real(self) -> Option<f64> {
        self.to_f64()
    }
}
impl Input for RmRatio {
    fn real(self) -> Option<f64> {
        let value = (self.num, self.den).to_fraction()?;
        if value.denom() == 1 {
            let size = value.numer().unsigned_abs();
            if 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
                return None;
            }
            (self.num, self.den).to_f64()
        } else {
            (self.num, self.den).to_f64()
        }
    }
}
pub(super) fn real(value: impl Input, name: &'static str) -> Boundary<f64> {
    value.real().ok_or_else(|| {
        Error::InvalidInput {
            name,
            reason: "zero denominator or integer cannot be held exactly in double",
        }
        .into()
    })
}
pub(super) unsafe fn convert<T: Input>(
    input: RmChebSlice<T>,
    work: RmChebSliceMut<f64>,
    name: &'static str,
) -> Boundary<RmChebSlice<f64>> {
    if input.ptr.is_null() && input.len != 0 {
        return Err(Failure::Null(name));
    }
    if input.len > isize::MAX as usize / size_of::<T>() {
        return Err(Error::InvalidInput {
            name,
            reason: "is too long",
        }
        .into());
    }
    // SAFETY: caller provides live disjoint writable work storage.
    let target = unsafe { write(work, "work")? };
    if target.len() < input.len {
        return Err(Error::SliceTooShort {
            name: "work",
            needed: input.len,
            found: target.len(),
        }
        .into());
    }
    if input.len != 0 {
        // SAFETY: caller provides aligned input storage; bounds and null checked above.
        let values = unsafe { core::slice::from_raw_parts(input.ptr, input.len) };
        for (out, value) in target.iter_mut().zip(values) {
            *out = real(*value, name)?;
        }
    }
    Ok(RmChebSlice {
        ptr: target.as_ptr(),
        len: input.len,
    })
}
