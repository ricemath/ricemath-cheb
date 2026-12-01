//! C boundary for the seed Chebyshev routines.
use core::{cell::Cell, ffi::c_char, mem::size_of, panic::AssertUnwindSafe};
use ricemath_cheb::{Error, Float, Interval};
use std::panic::catch_unwind;

macro_rules! codes {
    ($($name:ident = $value:literal, $doc:literal, $text:literal $(, [$pattern:pat])?;)*) => {
        $(#[doc = $doc] pub const $name: i32 = $value;)*
        /// The C status for a core error.
        pub fn error_status(e: &Error) -> i32 { match e { $($($pattern => $name,)?) * _ => RM_CHEB_UNKNOWN_ERROR } }
        /// The static, zero-terminated name of a status code.
        #[unsafe(no_mangle)]
        pub extern "C" fn rm_cheb_status_name(status: i32) -> *const c_char {
            match status { $($name => $text,)* _ => c"unknown" }.as_ptr()
        }
    };
}
codes! {
    RM_CHEB_OK = 0, "The call succeeded.", c"ok";
    RM_CHEB_INVALID_INPUT = 1, "An input is invalid.", c"invalid_input", [Error::InvalidInput { .. }];
    RM_CHEB_TOO_LARGE = 2, "A size exceeds the core limit.", c"too_large", [Error::TooLarge { .. }];
    RM_CHEB_LENGTH_MISMATCH = 3, "Slice lengths differ.", c"length_mismatch", [Error::LengthMismatch { .. }];
    RM_CHEB_SLICE_TOO_SHORT = 4, "A slice is too short.", c"slice_too_short", [Error::SliceTooShort { .. }];
    RM_CHEB_EMPTY_SLICE = 5, "A slice is empty.", c"empty_slice", [Error::EmptySlice { .. }];
    RM_CHEB_NO_CONVERGENCE = 6, "An iteration did not converge.", c"no_convergence", [Error::NoConvergence { .. }];
    RM_CHEB_NULL_POINTER = 7, "A required pointer is null.", c"null_pointer";
    RM_CHEB_PANIC = 8, "The core call panicked.", c"panic";
    RM_CHEB_UNKNOWN_ERROR = 9, "The core returned an unknown error.", c"unknown_error";
}
macro_rules! structure {
    ($name:ident $(<$t:ident>)?, $doc:literal, $($field:ident: $ty:ty => $help:literal),+) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name $(<$t>)? { $(#[doc = $help] pub $field: $ty),+ }
    };
}
structure!(RmChebSlice<T>, "An input array.", ptr: *const T => "The input pointer.", len: usize => "The number of elements.");
structure!(RmChebSliceMut<T>, "An output, work, or in-out array.", ptr: *mut T => "The writable pointer.", len: usize => "The number of elements.");
structure!(RmChebInterval<T>, "The ends of an interval.", a: T => "The left end.", b: T => "The right end.");
structure!(RmChebError, "An error record. Start with all zeros, then set status.
`InvalidInput` sets name and reason; `TooLarge` sets name, expected=max, found=value;
`LengthMismatch` sets name, expected, found; `SliceTooShort` sets name, expected=needed,
found; `EmptySlice` sets name; `NoConvergence` sets reason.
Text is cut at 27 or 79 bytes and ends with a zero byte.",
    expected: u64 => "The required size or limit.", found: u64 => "The supplied size.",
    status: i32 => "The status code.", name: [c_char; 28] => "The argument name, terminated by zero.",
    reason: [c_char; 80] => "The reason, terminated by zero.");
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
        *dest = c_char::from_ne_bytes([src]);
    }
}
/// A zero-filled C record with the fields of a core error.
#[must_use]
pub fn error_record(e: &Error) -> RmChebError {
    let mut r = RmChebError {
        status: error_status(e),
        ..ZERO
    };
    let (name, reason, expected, found) = match *e {
        Error::InvalidInput { name, reason } => (name, reason, 0, 0),
        Error::TooLarge { name, value, max } => (name, "", max, value),
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => (name, "", expected, found),
        Error::SliceTooShort {
            name,
            needed,
            found,
        } => (name, "", needed, found),
        Error::EmptySlice { name } => (name, "", 0, 0),
        Error::NoConvergence { reason } => ("", reason, 0, 0),
        _ => ("", "", 0, 0),
    };
    text(&mut r.name, name);
    text(&mut r.reason, reason);
    r.expected = expected as u64;
    r.found = found as u64;
    r
}
enum Failure {
    Core(Error),
    Null(&'static str),
}
type Boundary<T = ()> = Result<T, Failure>;
type Core<T = ()> = Result<T, Error>;
impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
fn check<T: Float>(ptr: *const T, len: usize, name: &'static str) -> Boundary {
    if ptr.is_null() && len > 0 {
        return Err(Failure::Null(name));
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
unsafe fn read<'a, T: Float>(s: RmChebSlice<T>, name: &'static str) -> Boundary<&'a [T]> {
    check(s.ptr, s.len, name)?;
    if s.len == 0 {
        return Ok(&[]);
    }
    // SAFETY: the caller guarantees a live aligned input; check bounds its byte length.
    Ok(unsafe { core::slice::from_raw_parts(s.ptr, s.len) })
}
unsafe fn write<'a, T: Float>(s: RmChebSliceMut<T>, name: &'static str) -> Boundary<&'a mut [T]> {
    check(s.ptr, s.len, name)?;
    if s.len == 0 {
        return Ok(&mut []);
    }
    // SAFETY: the caller guarantees exclusive aligned storage; check bounds its byte length.
    Ok(unsafe { core::slice::from_raw_parts_mut(s.ptr, s.len) })
}
fn run(f: impl FnOnce() -> Boundary) -> i32 {
    let r = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => ZERO,
        Ok(Err(Failure::Core(e))) => error_record(&e),
        Ok(Err(Failure::Null(name))) => {
            let mut r = RmChebError {
                status: RM_CHEB_NULL_POINTER,
                ..ZERO
            };
            text(&mut r.name, name);
            r
        }
        Err(_) => RmChebError {
            status: RM_CHEB_PANIC,
            ..ZERO
        },
    };
    LAST.set(r);
    r.status
}
unsafe fn points<T: Float>(f: fn(&mut [T]) -> Core, out: RmChebSliceMut<T>) -> Boundary {
    // SAFETY: the export caller guarantees writable output storage.
    f(unsafe { write(out, "out")? }).map_err(Into::into)
}
unsafe fn transform<T: Float>(
    f: fn(&[T], &mut [T]) -> Core,
    a: RmChebSlice<T>,
    b: RmChebSliceMut<T>,
    names: (&'static str, &'static str),
) -> Boundary {
    // SAFETY: the export caller guarantees live input storage.
    let a = unsafe { read(a, names.0)? };
    // SAFETY: the export caller guarantees writable storage disjoint from the input.
    let b = unsafe { write(b, names.1)? };
    f(a, b).map_err(Into::into)
}
unsafe fn scalar<T: Float>(out: *mut T, f: impl FnOnce() -> Boundary<T>) -> Boundary {
    if out.is_null() {
        return Err(Failure::Null("out"));
    }
    let value = f()?;
    // SAFETY: the export caller guarantees writable scalar storage.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn eval<T: Float>(
    f: impl FnOnce(&[T]) -> Core<T>,
    coeffs: RmChebSlice<T>,
    out: *mut T,
) -> Boundary {
    let value = || {
        // SAFETY: the export caller guarantees valid input storage.
        let coeffs = unsafe { read(coeffs, "coeffs")? };
        Ok(f(coeffs)?)
    };
    // SAFETY: the export caller guarantees valid scalar storage.
    unsafe { scalar(out, value) }
}
macro_rules! exports {
    (@call eval, $core:ident, $c:ident, $x:ident, $out:ident) => { eval(|c| ricemath_cheb::$core(c, $x), $c, $out) };
    (@call eval_on, $core:ident, $iv:ident, $c:ident, $x:ident, $out:ident) => { eval(|c| ricemath_cheb::$core(Interval::new($iv.a, $iv.b)?, c, $x), $c, $out) };
    (@call $helper:ident, $core:ident, $($arg:expr),*) => { $helper(ricemath_cheb::$core, $($arg),*) };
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
            run(|| unsafe { exports!(@call $helper, $core, $($arg),* $(, $names)?) })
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
/// The static, zero-terminated core version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cheb_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    macro_rules! array {
        ($name:ident, $ty:ident, $method:ident, $($mut:tt)?) => {
            fn $name<T>(v: & $($mut)? [T]) -> $ty<T> { $ty { ptr: v.$method(), len: v.len() } }
        };
    }
    array!(input, RmChebSlice, as_ptr,);
    array!(output, RmChebSliceMut, as_mut_ptr, mut);
    fn last() -> RmChebError {
        let mut e = ZERO;
        // SAFETY: e is writable for one record.
        assert_eq!(unsafe { rm_cheb_last_error(&raw mut e) }, 0);
        e
    }
    fn text(v: &[c_char]) -> Vec<u8> {
        v.iter()
            .take_while(|&&b| b != 0)
            .map(|&b| b.to_ne_bytes()[0])
            .collect()
    }
    macro_rules! call {
        ($call:expr) => {{
            // SAFETY: test arrays are live, aligned, and disjoint. Scalar outputs are writable.
            // Invalid pointers are used only on paths that reject them before access.
            unsafe { $call }
        }};
    }
    macro_rules! cases {
        ($test:ident, $t:ty, $first:ident, $second:ident, $eval:ident, $on:ident, $( $c:ident => $r:ident ),+) => {
            #[test]
            fn $test() {
                let mut a: [$t; 5] = [0.0; 5]; let mut b = a;
                {
                    let pairs: [(unsafe extern "C" fn(RmChebSliceMut<$t>) -> i32, fn(&mut [$t]) -> Core); 2] = [($first, ricemath_cheb::chebyshev_points_first::<$t>), ($second, ricemath_cheb::chebyshev_points_second::<$t>)];
                    for (c, r) in pairs {
                        assert_eq!(call!(c(output(&mut a))), 0); r(&mut b).unwrap();
                        assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits));
                    }
                    let coeffs: [$t; 3] = [0.5, -0.25, 0.125]; let mut y: $t = 99.0;
                    assert_eq!(call!($eval(input(&coeffs), 0.3, &raw mut y)), 0);
                    assert_eq!(y.to_bits(), ricemath_cheb::eval_series(&coeffs, 0.3).unwrap().to_bits());
                    let iv = RmChebInterval { a: 0.0, b: 2.0 };
                    assert_eq!(call!($on(iv, input(&coeffs), 1.5, &raw mut y)), 0);
                    assert_eq!(y.to_bits(), ricemath_cheb::eval_series_on(ricemath_cheb::Interval::new(0.0, 2.0).unwrap(), &coeffs, 1.5).unwrap().to_bits());
                    $(let values: [$t; 4] = [1.0, 2.0, 4.0, 3.0]; let mut a: [$t; 4] = [0.0; 4]; let mut b = a;
                    assert_eq!(call!($c(input(&values), output(&mut a))), 0); ricemath_cheb::$r(&values, &mut b).unwrap();
                    assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits));
                    assert_eq!(call!($c(input(&values), output(&mut a[..3]))), 3);
                    assert_eq!((last().expected, last().found), (4, 3));)+
                    for (len, status) in [(0, 5), (3, 7)] {
                        y = 99.0; assert_eq!(call!($eval(RmChebSlice { ptr: ptr::null(), len }, 0.3, &raw mut y)), status);
                        assert_eq!(y, 99.0); assert_eq!(text(&last().name), b"coeffs");
                    }
                    assert_eq!(call!($eval(RmChebSlice { ptr: coeffs.as_ptr(), len: usize::MAX }, 0.3, &raw mut y)), 1);
                    assert_eq!(text(&last().reason), b"is too long"); assert_eq!(text(&last().name), b"coeffs"); assert_eq!(y, 99.0);
                    assert_eq!(call!($on(RmChebInterval { a: 2.0, b: 1.0 }, input(&coeffs), 1.5, &raw mut y)), 1);
                    assert_eq!(text(&last().name), b"b"); assert_eq!(y, 99.0);
                    assert_eq!(call!($on(iv, RmChebSlice { ptr: ptr::null(), len: 1 }, 1.0, ptr::null_mut())), 7);
                    assert_eq!(text(&last().name), b"out");
                    let saved = last(); assert_eq!(call!(rm_cheb_last_error(ptr::null_mut())), 7); assert_eq!(last(), saved);
                    assert_eq!(call!($eval(input(&coeffs), 0.3, ptr::null_mut())), 7); assert_eq!(text(&last().name), b"out");
                    let mut large = vec![0.0; 4098]; assert_eq!(call!($first(output(&mut large))), 2);
                    assert_eq!((last().expected, last().found), (4097, 4098));
                    assert_eq!(run(|| panic!("boundary test")), 8);
                    assert_eq!(last(), RmChebError { status: 8, ..ZERO });
                    let e = error_record(&Error::InvalidInput { name: "abcdefghijklmnopqrstuvwxyz0123456789", reason: "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz0123456789" });
                    assert_eq!((text(&e.name).len(), text(&e.reason).len()), (27, 79));
                    assert_eq!((e.name[27], e.reason[79]), (0, 0));
                    assert_eq!(call!($eval(input(&coeffs), 0.3, &raw mut y)), 0); assert_eq!(last(), ZERO);
                }
            }
        };
    }
    cases!(double, f64, rm_cheb_chebyshev_points_first, rm_cheb_chebyshev_points_second, rm_cheb_eval_series, rm_cheb_eval_series_on, rm_cheb_values_to_coeffs => values_to_coeffs, rm_cheb_coeffs_to_values => coeffs_to_values, rm_cheb_values_first_to_coeffs => values_first_to_coeffs, rm_cheb_coeffs_to_values_first => coeffs_to_values_first);
    cases!(single, f32, rm_cheb_chebyshev_points_first_f32, rm_cheb_chebyshev_points_second_f32, rm_cheb_eval_series_f32, rm_cheb_eval_series_on_f32, rm_cheb_values_to_coeffs_f32 => values_to_coeffs, rm_cheb_coeffs_to_values_f32 => coeffs_to_values, rm_cheb_values_first_to_coeffs_f32 => values_first_to_coeffs, rm_cheb_coeffs_to_values_first_f32 => coeffs_to_values_first);
    macro_rules! layout {
        ($ty:ty, $size:literal, $($field:ident: $offset:literal),+) => {
            assert_eq!(size_of::<$ty>(), $size);
            $(assert_eq!(offset_of!($ty, $field), $offset);)+
        };
    }
    #[test]
    fn metadata_and_layout() {
        layout!(RmChebError, 128, expected: 0, found: 8, status: 16, name: 20, reason: 48);
        if size_of::<usize>() == 8 {
            layout!(RmChebSlice<f64>, 16, ptr: 0, len: 8);
            layout!(RmChebSliceMut<f64>, 16, ptr: 0, len: 8);
        }
        layout!(RmChebInterval<f64>, 16, a: 0, b: 8);
        layout!(RmChebInterval<f32>, 8, a: 0, b: 4);
    }
    #[test]
    fn metadata() {
        let names = "ok invalid_input too_large length_mismatch slice_too_short empty_slice no_convergence null_pointer panic unknown_error";
        for (i, s) in (0_i32..).zip(names.split_whitespace()) {
            // SAFETY: the function returns a static zero-terminated string.
            let name = unsafe { CStr::from_ptr(rm_cheb_status_name(i)) };
            assert_eq!(name.to_str().unwrap(), s);
        }
        // SAFETY: the function returns a static zero-terminated string.
        let unknown = unsafe { CStr::from_ptr(rm_cheb_status_name(99)) };
        assert_eq!(unknown, c"unknown");
        // SAFETY: the function returns a static zero-terminated string.
        let version = unsafe { CStr::from_ptr(rm_cheb_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_cheb::VERSION);
    }
}
