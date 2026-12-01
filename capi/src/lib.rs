//! C boundary for the seed Chebyshev routines.
use ricemath_cheb::{Error, Float, Interval};
use std::{
    cell::Cell,
    ffi::c_char,
    mem::size_of,
    panic::{AssertUnwindSafe, catch_unwind},
};

macro_rules! codes {
    ($($name:ident = $value:literal, $doc:literal;)*) => {$(#[doc = $doc] pub const $name: i32 = $value;)*};
}
codes! {
    RM_CHEB_OK = 0, "The call succeeded.";
    RM_CHEB_INVALID_INPUT = 1, "An input is invalid.";
    RM_CHEB_TOO_LARGE = 2, "A size exceeds the core limit.";
    RM_CHEB_LENGTH_MISMATCH = 3, "Slice lengths differ.";
    RM_CHEB_SLICE_TOO_SHORT = 4, "A slice is too short.";
    RM_CHEB_EMPTY_SLICE = 5, "A slice is empty.";
    RM_CHEB_NO_CONVERGENCE = 6, "An iteration did not converge.";
    RM_CHEB_NULL_POINTER = 7, "A required pointer is null.";
    RM_CHEB_PANIC = 8, "The core call panicked.";
    RM_CHEB_UNKNOWN_ERROR = 9, "The core returned an unknown error.";
}
/// An input array.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmChebSlice<T> {
    /// The input pointer.
    pub ptr: *const T,
    /// The number of elements.
    pub len: usize,
}
/// An output, work, or in-out array.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmChebSliceMut<T> {
    /// The writable pointer.
    pub ptr: *mut T,
    /// The number of elements.
    pub len: usize,
}
/// The ends of an interval.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmChebInterval<T> {
    /// The left end.
    pub a: T,
    /// The right end.
    pub b: T,
}
/// An error record. Start with all zeros, then set `status`.
/// InvalidInput sets name and reason; TooLarge sets name, expected=max, found=value;
/// LengthMismatch sets name, expected, found; SliceTooShort sets name, expected=needed,
/// found; EmptySlice sets name; NoConvergence sets reason.
/// Text is cut at 27 or 79 bytes and ends with a zero byte.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmChebError {
    /// The required size or limit.
    pub expected: u64,
    /// The supplied size.
    pub found: u64,
    /// The status code.
    pub status: i32,
    /// The argument name, terminated by zero.
    pub name: [c_char; 28],
    /// The reason, terminated by zero.
    pub reason: [c_char; 80],
}
const ZERO: RmChebError = RmChebError {
    expected: 0,
    found: 0,
    status: 0,
    name: [0; 28],
    reason: [0; 80],
};
std::thread_local! { static LAST: Cell<RmChebError> = const { Cell::new(ZERO) }; }
fn text<const N: usize>(out: &mut [c_char; N], s: &str) {
    for (dest, src) in out[..N - 1].iter_mut().zip(s.bytes()) {
        *dest = src as c_char;
    }
}
/// The C status for a core error.
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_CHEB_INVALID_INPUT,
        Error::TooLarge { .. } => RM_CHEB_TOO_LARGE,
        Error::LengthMismatch { .. } => RM_CHEB_LENGTH_MISMATCH,
        Error::SliceTooShort { .. } => RM_CHEB_SLICE_TOO_SHORT,
        Error::EmptySlice { .. } => RM_CHEB_EMPTY_SLICE,
        Error::NoConvergence { .. } => RM_CHEB_NO_CONVERGENCE,
        _ => RM_CHEB_UNKNOWN_ERROR,
    }
}
/// A zero-filled C record with the fields of a core error.
pub fn error_record(e: &Error) -> RmChebError {
    let mut r = RmChebError {
        status: error_status(e),
        ..ZERO
    };
    let name = match *e {
        Error::InvalidInput { name, reason } => {
            text(&mut r.reason, reason);
            name
        }
        Error::TooLarge { name, value, max } => {
            r.expected = max as u64;
            r.found = value as u64;
            name
        }
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => {
            r.expected = expected as u64;
            r.found = found as u64;
            name
        }
        Error::SliceTooShort {
            name,
            needed,
            found,
        } => {
            r.expected = needed as u64;
            r.found = found as u64;
            name
        }
        Error::EmptySlice { name } => name,
        Error::NoConvergence { reason } => {
            text(&mut r.reason, reason);
            ""
        }
        _ => "",
    };
    text(&mut r.name, name);
    r
}
impl From<Error> for RmChebError {
    fn from(e: Error) -> Self {
        error_record(&e)
    }
}
fn null(name: &str) -> RmChebError {
    let mut r = RmChebError {
        status: RM_CHEB_NULL_POINTER,
        ..ZERO
    };
    text(&mut r.name, name);
    r
}
fn check<T: Float>(ptr: *const T, len: usize, name: &'static str) -> Result<(), RmChebError> {
    if ptr.is_null() && len > 0 {
        return Err(null(name));
    }
    if len > isize::MAX as usize / size_of::<T>() {
        return Err(Error::InvalidInput {
            name,
            reason: "is too long",
        }
        .into());
    }
    Ok(())
}
unsafe fn read<'a, T: Float>(
    s: RmChebSlice<T>,
    name: &'static str,
) -> Result<&'a [T], RmChebError> {
    check(s.ptr, s.len, name)?;
    if s.len == 0 {
        return Ok(&[]);
    }
    // SAFETY: the caller guarantees a live aligned input; check bounds its byte length.
    Ok(unsafe { core::slice::from_raw_parts(s.ptr, s.len) })
}
unsafe fn write<'a, T: Float>(
    s: RmChebSliceMut<T>,
    name: &'static str,
) -> Result<&'a mut [T], RmChebError> {
    check(s.ptr, s.len, name)?;
    if s.len == 0 {
        return Ok(&mut []);
    }
    // SAFETY: the caller guarantees exclusive aligned storage; check bounds its byte length.
    Ok(unsafe { core::slice::from_raw_parts_mut(s.ptr, s.len) })
}
fn run(f: impl FnOnce() -> Result<(), RmChebError>) -> i32 {
    let r = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => ZERO,
        Ok(Err(e)) => e,
        Err(_) => RmChebError {
            status: RM_CHEB_PANIC,
            ..ZERO
        },
    };
    LAST.set(r);
    r.status
}
unsafe fn points<T: Float>(
    f: fn(&mut [T]) -> Result<(), Error>,
    out: RmChebSliceMut<T>,
) -> Result<(), RmChebError> {
    // SAFETY: the export caller guarantees writable output storage.
    f(unsafe { write(out, "out")? }).map_err(Into::into)
}
unsafe fn transform<T: Float>(
    f: fn(&[T], &mut [T]) -> Result<(), Error>,
    a: RmChebSlice<T>,
    b: RmChebSliceMut<T>,
    names: (&'static str, &'static str),
) -> Result<(), RmChebError> {
    // SAFETY: the export caller guarantees live disjoint input and output storage.
    unsafe { f(read(a, names.0)?, write(b, names.1)?).map_err(Into::into) }
}
unsafe fn scalar<T: Float>(
    out: *mut T,
    f: impl FnOnce() -> Result<T, RmChebError>,
) -> Result<(), RmChebError> {
    if out.is_null() {
        return Err(null("out"));
    }
    let value = f()?;
    // SAFETY: the export caller guarantees writable scalar storage.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn eval<T: Float>(
    f: fn(&[T], T) -> Result<T, Error>,
    coeffs: RmChebSlice<T>,
    x: T,
    out: *mut T,
) -> Result<(), RmChebError> {
    // SAFETY: the export caller guarantees valid input and scalar storage.
    unsafe { scalar(out, || Ok(f(read(coeffs, "coeffs")?, x)?)) }
}
unsafe fn eval_on<T: Float>(
    f: fn(Interval<T>, &[T], T) -> Result<T, Error>,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    t: T,
    out: *mut T,
) -> Result<(), RmChebError> {
    // SAFETY: the export caller guarantees valid input and scalar storage.
    unsafe {
        scalar(out, || {
            let c = read(coeffs, "coeffs")?;
            Ok(f(Interval::new(iv.a, iv.b)?, c, t)?)
        })
    }
}
macro_rules! exports {
    (@ty S, $t:ty) => { RmChebSlice<$t> }; (@ty M, $t:ty) => { RmChebSliceMut<$t> };
    (@ty I, $t:ty) => { RmChebInterval<$t> }; (@ty V, $t:ty) => { $t }; (@ty O, $t:ty) => { *mut $t };
    ($name:ident, $single:ident, $helper:ident, $core:ident, ($($arg:ident : $kind:ident),*) $(, $names:expr)?) => {
        exports!(@one $name, f64, $helper, $core, ($($arg:$kind),*) $(, $names)?);
        exports!(@one $single, f32, $helper, $core, ($($arg:$kind),*) $(, $names)?);
    };
    (@one $name:ident, $t:ty, $helper:ident, $core:ident, ($($arg:ident:$kind:ident),*) $(, $names:expr)?) => {
        #[doc = concat!("Call the core routine `", stringify!($core), "`.

# Safety
Nonempty arrays must be aligned, live, and valid for their lengths. Outputs must be writable and exclusive. Input and output storage must not overlap. Scalar outputs must be aligned and writable when nonnull.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: exports!(@ty $kind, $t)),*) -> i32 {
            // SAFETY: the C caller guarantees the documented storage requirements.
            run(|| unsafe { $helper(ricemath_cheb::$core, $($arg),* $(, $names)?) })
        }
    };
}
exports!(rm_cheb_chebyshev_points_first, rm_cheb_chebyshev_points_first_f32, points, chebyshev_points_first, (out:M));
exports!(rm_cheb_chebyshev_points_second, rm_cheb_chebyshev_points_second_f32, points, chebyshev_points_second, (out:M));
exports!(rm_cheb_eval_series, rm_cheb_eval_series_f32, eval, eval_series, (coeffs:S, x:V, out:O));
exports!(rm_cheb_eval_series_on, rm_cheb_eval_series_on_f32, eval_on, eval_series_on, (interval:I, coeffs:S, t:V, out:O));
exports!(rm_cheb_values_to_coeffs, rm_cheb_values_to_coeffs_f32, transform, values_to_coeffs, (values:S, coeffs:M), ("values", "coeffs"));
exports!(rm_cheb_coeffs_to_values, rm_cheb_coeffs_to_values_f32, transform, coeffs_to_values, (coeffs:S, values:M), ("coeffs", "values"));
exports!(rm_cheb_values_first_to_coeffs, rm_cheb_values_first_to_coeffs_f32, transform, values_first_to_coeffs, (values:S, coeffs:M), ("values", "coeffs"));
exports!(rm_cheb_coeffs_to_values_first, rm_cheb_coeffs_to_values_first_f32, transform, coeffs_to_values_first, (coeffs:S, values:M), ("coeffs", "values"));
/// Copy the calling thread's record without changing it. A null output returns 7.
/// # Safety
/// A nonnull output must be aligned and writable for one record.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cheb_last_error(out: *mut RmChebError) -> i32 {
    if out.is_null() {
        return RM_CHEB_NULL_POINTER;
    }
    // SAFETY: the caller guarantees storage for one record.
    unsafe {
        out.write(LAST.get());
    }
    RM_CHEB_OK
}
/// The static, zero-terminated name of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cheb_status_name(status: i32) -> *const c_char {
    match status {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"too_large",
        3 => c"length_mismatch",
        4 => c"slice_too_short",
        5 => c"empty_slice",
        6 => c"no_convergence",
        7 => c"null_pointer",
        8 => c"panic",
        9 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// The static, zero-terminated core version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cheb_version() -> *const c_char {
    static VERSION: [u8; ricemath_cheb::VERSION.len() + 1] = const {
        let mut out = [0; ricemath_cheb::VERSION.len() + 1];
        let mut i = 0;
        while i < ricemath_cheb::VERSION.len() {
            out[i] = ricemath_cheb::VERSION.as_bytes()[i];
            i += 1;
        }
        out
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    fn input<T>(v: &[T]) -> RmChebSlice<T> {
        RmChebSlice {
            ptr: v.as_ptr(),
            len: v.len(),
        }
    }
    fn output<T>(v: &mut [T]) -> RmChebSliceMut<T> {
        RmChebSliceMut {
            ptr: v.as_mut_ptr(),
            len: v.len(),
        }
    }
    fn last() -> RmChebError {
        let mut e = ZERO;
        // SAFETY: e is writable for one record.
        assert_eq!(unsafe { rm_cheb_last_error(&mut e) }, 0);
        e
    }
    fn text(v: &[c_char]) -> Vec<u8> {
        v.iter()
            .take_while(|&&b| b != 0)
            .map(|&b| b as u8)
            .collect()
    }
    macro_rules! cases {
        ($test:ident, $t:ty, $first:ident, $second:ident, $eval:ident, $on:ident, $( $c:ident => $r:ident ),+) => {
            #[test]
            fn $test() {
                let mut a = [0.0 as $t; 5]; let mut b = a;
                // SAFETY: all arrays are live, aligned, and disjoint; scalar outputs are writable.
                unsafe {
                    for (c, r) in [($first as unsafe extern "C" fn(RmChebSliceMut<$t>) -> i32, ricemath_cheb::chebyshev_points_first::<$t> as fn(&mut [$t]) -> _), ($second, ricemath_cheb::chebyshev_points_second::<$t>)] {
                        assert_eq!(c(output(&mut a)), 0); r(&mut b).unwrap();
                        assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits));
                    }
                    let coeffs = [0.5 as $t, -0.25, 0.125]; let mut y = 99.0 as $t;
                    assert_eq!($eval(input(&coeffs), 0.3, &mut y), 0);
                    assert_eq!(y.to_bits(), ricemath_cheb::eval_series(&coeffs, 0.3).unwrap().to_bits());
                    let iv = RmChebInterval { a: 0.0, b: 2.0 };
                    assert_eq!($on(iv, input(&coeffs), 1.5, &mut y), 0);
                    assert_eq!(y.to_bits(), ricemath_cheb::eval_series_on(ricemath_cheb::Interval::new(0.0, 2.0).unwrap(), &coeffs, 1.5).unwrap().to_bits());
                    $(let values = [1.0 as $t, 2.0, 4.0, 3.0]; let mut a = [0.0 as $t; 4]; let mut b = a;
                    assert_eq!($c(input(&values), output(&mut a)), 0); ricemath_cheb::$r(&values, &mut b).unwrap();
                    assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits));)+
                    for (len, status) in [(0, 5), (3, 7)] {
                        y = 99.0; assert_eq!($eval(RmChebSlice { ptr: ptr::null(), len }, 0.3, &mut y), status);
                        assert_eq!(y, 99.0); assert_eq!(text(&last().name), b"coeffs");
                    }
                    assert_eq!($eval(RmChebSlice { ptr: coeffs.as_ptr(), len: usize::MAX }, 0.3, &mut y), 1);
                    assert_eq!(text(&last().reason), b"is too long"); assert_eq!(text(&last().name), b"coeffs"); assert_eq!(y, 99.0);
                    assert_eq!($on(RmChebInterval { a: 2.0, b: 1.0 }, input(&coeffs), 1.5, &mut y), 1);
                    assert_eq!(text(&last().name), b"b");
                    assert_eq!($eval(input(&coeffs), 0.3, ptr::null_mut()), 7); assert_eq!(text(&last().name), b"out");
                    let mut large = [0.0 as $t; 4098]; assert_eq!($first(output(&mut large)), 2);
                    assert_eq!((last().expected, last().found), (4097, 4098));
                    assert_eq!($eval(input(&coeffs), 0.3, &mut y), 0); assert_eq!(last(), ZERO);
                }
            }
        };
    }
    cases!(double, f64, rm_cheb_chebyshev_points_first, rm_cheb_chebyshev_points_second, rm_cheb_eval_series, rm_cheb_eval_series_on, rm_cheb_values_to_coeffs => values_to_coeffs, rm_cheb_coeffs_to_values => coeffs_to_values, rm_cheb_values_first_to_coeffs => values_first_to_coeffs, rm_cheb_coeffs_to_values_first => coeffs_to_values_first);
    cases!(single, f32, rm_cheb_chebyshev_points_first_f32, rm_cheb_chebyshev_points_second_f32, rm_cheb_eval_series_f32, rm_cheb_eval_series_on_f32, rm_cheb_values_to_coeffs_f32 => values_to_coeffs, rm_cheb_coeffs_to_values_f32 => coeffs_to_values, rm_cheb_values_first_to_coeffs_f32 => values_first_to_coeffs, rm_cheb_coeffs_to_values_first_f32 => coeffs_to_values_first);
    #[test]
    fn metadata_and_layout() {
        assert_eq!(size_of::<RmChebError>(), 128);
        assert_eq!(
            (
                offset_of!(RmChebError, found),
                offset_of!(RmChebError, status),
                offset_of!(RmChebError, name),
                offset_of!(RmChebError, reason)
            ),
            (8, 16, 20, 48)
        );
        if size_of::<usize>() == 8 {
            assert_eq!(
                (
                    size_of::<RmChebSlice<f64>>(),
                    offset_of!(RmChebSlice<f64>, len)
                ),
                (16, 8)
            );
        }
        assert_eq!(
            (
                size_of::<RmChebInterval<f64>>(),
                offset_of!(RmChebInterval<f64>, b)
            ),
            (16, 8)
        );
        assert_eq!(
            (
                size_of::<RmChebInterval<f32>>(),
                offset_of!(RmChebInterval<f32>, b)
            ),
            (8, 4)
        );
        for (i, s) in [
            "ok",
            "invalid_input",
            "too_large",
            "length_mismatch",
            "slice_too_short",
            "empty_slice",
            "no_convergence",
            "null_pointer",
            "panic",
            "unknown_error",
        ]
        .iter()
        .enumerate()
        {
            // SAFETY: status names and version are static nul-terminated strings.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_cheb_status_name(i as i32)) }
                    .to_str()
                    .unwrap(),
                *s
            );
        }
        // SAFETY: both functions return static nul-terminated strings.
        unsafe {
            assert_eq!(CStr::from_ptr(rm_cheb_status_name(99)), c"unknown");
            assert_eq!(
                CStr::from_ptr(rm_cheb_version()).to_str().unwrap(),
                ricemath_cheb::VERSION
            );
        }
    }
}
