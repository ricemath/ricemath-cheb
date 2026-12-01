//! C boundary for Chebyshev routines.
use ricemath_cheb::{Error, Float, Interval};
use std::{
    cell::Cell,
    ffi::c_char,
    mem::size_of,
    panic::{AssertUnwindSafe, catch_unwind},
};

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
InvalidInput sets name and reason; TooLarge sets name, expected=max, found=value;
LengthMismatch sets name, expected, found; SliceTooShort sets name, expected=needed,
found; EmptySlice sets name; NoConvergence sets reason.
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
        *dest = src as c_char;
    }
}
/// A zero-filled C record with the fields of a core error.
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
    // SAFETY: the export caller guarantees live disjoint input and output storage.
    unsafe { f(read(a, names.0)?, write(b, names.1)?).map_err(Into::into) }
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
    // SAFETY: the export caller guarantees valid input and scalar storage.
    unsafe { scalar(out, || Ok(f(read(coeffs, "coeffs")?)?)) }
}
unsafe fn interpolate<T: Float>(
    f: fn(&[T], T) -> Core<T>,
    values: RmChebSlice<T>,
    x: T,
    out: *mut T,
) -> Boundary {
    // SAFETY: the export caller guarantees valid input and scalar storage.
    unsafe { scalar(out, || Ok(f(read(values, "values")?, x)?)) }
}
unsafe fn calculus<T: Float>(
    f: fn(Interval<T>, &[T], &mut [T]) -> Core,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees valid disjoint slices.
    let (c, o) = unsafe { (read(coeffs, "coeffs")?, write(out, "out")?) };
    f(Interval::new(iv.a, iv.b)?, c, o).map_err(Into::into)
}
unsafe fn definite<T: Float>(
    f: fn(Interval<T>, &[T]) -> Core<T>,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    out: *mut T,
) -> Boundary {
    // SAFETY: the export caller guarantees valid input and scalar storage.
    unsafe {
        scalar(out, || {
            let c = read(coeffs, "coeffs")?;
            Ok(f(Interval::new(iv.a, iv.b)?, c)?)
        })
    }
}
unsafe fn algebra<T: Float>(
    f: fn(&[T], &[T], &mut [T]) -> Core,
    a: RmChebSlice<T>,
    b: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees valid disjoint slices.
    unsafe { f(read(a, "a")?, read(b, "b")?, write(out, "out")?).map_err(Into::into) }
}
unsafe fn eigen<T: Float>(
    f: fn(&mut [T], usize, &mut [T], &mut [T]) -> Core,
    h: RmChebSliceMut<T>,
    n: usize,
    re: RmChebSliceMut<T>,
    im: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees valid disjoint slices.
    unsafe { f(write(h, "h")?, n, write(re, "re")?, write(im, "im")?).map_err(Into::into) }
}
type RootRoutine<T> = fn(Interval<T>, &[T], &mut [T], &mut [T]) -> Core<usize>;
unsafe fn roots<T: Float>(
    f: RootRoutine<T>,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
    work: RmChebSliceMut<T>,
    count: *mut usize,
) -> Boundary {
    if count.is_null() {
        return Err(Failure::Null("count"));
    }
    // SAFETY: the export caller guarantees valid disjoint slices.
    let (c, o, w) = unsafe {
        (
            read(coeffs, "coeffs")?,
            write(out, "out")?,
            write(work, "work")?,
        )
    };
    let n = f(Interval::new(iv.a, iv.b)?, c, o, w)?;
    // SAFETY: the export caller guarantees writable count storage.
    unsafe {
        count.write(n);
    }
    Ok(())
}
macro_rules! exports {
    (@length barycentric_weights_first) => { "Writes weights for out.len points." };
    (@length barycentric_weights_second) => { "Writes weights for out.len points." };
    (@length barycentric_eval) => { "Writes one scalar value." };
    (@length barycentric_eval_first) => { "Writes one scalar value." };
    (@length derivative) => { "Output length must be N = coeffs.len." };
    (@length integral) => { "Output length must be N + 1, where N = coeffs.len." };
    (@length definite_integral) => { "Writes one scalar value." };
    (@length series_add) => { "Output length must be max(a.len, b.len)." };
    (@length series_multiply) => { "Output length can be any length from 1 to 4097." };
    (@length hessenberg_eigenvalues) => { "Requires h.len = n * n and re.len = im.len = n. Overwrites h." };
    (@length roots) => { "For trimmed degree d, out needs at least d values and work needs at least d * d + 2 * d. Writes count only on success." };
    (@length $core:ident) => { "" };
    (@call eval, $core:ident, $c:ident, $x:ident, $out:ident) => { eval(|c| ricemath_cheb::$core(c, $x), $c, $out) };
    (@call eval_on, $core:ident, $iv:ident, $c:ident, $x:ident, $out:ident) => { eval(|c| ricemath_cheb::$core(Interval::new($iv.a, $iv.b)?, c, $x), $c, $out) };
    (@call $helper:ident, $core:ident, $($arg:expr),*) => { $helper(ricemath_cheb::$core, $($arg),*) };
    (@ty N, $t:ty) => { usize }; (@ty C, $t:ty) => { *mut usize };
    (@ty S, $t:ty) => { RmChebSlice<$t> }; (@ty M, $t:ty) => { RmChebSliceMut<$t> };
    (@ty I, $t:ty) => { RmChebInterval<$t> }; (@ty V, $t:ty) => { $t }; (@ty O, $t:ty) => { *mut $t };
    ($name:ident, $single:ident, $helper:ident, $core:ident, ($($arg:ident : $kind:ident),*) $(, $names:expr)?) => {
        exports!(@one $name, f64, $helper, $core, ($($arg:$kind),*) $(, $names)?);
        exports!(@one $single, f32, $helper, $core, ($($arg:$kind),*) $(, $names)?);
    };
    (@one $name:ident, $t:ty, $helper:ident, $core:ident, ($($arg:ident:$kind:ident),*) $(, $names:expr)?) => {
        #[doc = concat!("Call the core routine `", stringify!($core), "`. ", exports!(@length $core), "

# Safety
Each slice must point to len valid values; a null pointer is permitted for length zero. Nonempty slices must be aligned and live. Output, work, and in-out slices must be writable and must not overlap any other slice of the call. Scalar outputs must be aligned and writable when nonnull.")]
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
exports!(rm_cheb_barycentric_weights_first, rm_cheb_barycentric_weights_first_f32, points, barycentric_weights_first, (out:M));
exports!(rm_cheb_barycentric_weights_second, rm_cheb_barycentric_weights_second_f32, points, barycentric_weights_second, (out:M));
exports!(rm_cheb_barycentric_eval, rm_cheb_barycentric_eval_f32, interpolate, barycentric_eval, (values:S, x:V, out:O));
exports!(rm_cheb_barycentric_eval_first, rm_cheb_barycentric_eval_first_f32, interpolate, barycentric_eval_first, (values:S, x:V, out:O));
exports!(rm_cheb_derivative, rm_cheb_derivative_f32, calculus, derivative, (interval:I, coeffs:S, out:M));
exports!(rm_cheb_integral, rm_cheb_integral_f32, calculus, integral, (interval:I, coeffs:S, out:M));
exports!(rm_cheb_definite_integral, rm_cheb_definite_integral_f32, definite, definite_integral, (interval:I, coeffs:S, out:O));
exports!(rm_cheb_series_add, rm_cheb_series_add_f32, algebra, series_add, (a:S, b:S, out:M));
exports!(rm_cheb_series_multiply, rm_cheb_series_multiply_f32, algebra, series_multiply, (a:S, b:S, out:M));
exports!(rm_cheb_hessenberg_eigenvalues, rm_cheb_hessenberg_eigenvalues_f32, eigen, hessenberg_eigenvalues, (h:M, n:N, re:M, im:M));
exports!(rm_cheb_roots, rm_cheb_roots_f32, roots, roots, (interval:I, coeffs:S, out:M, work:M, count:C));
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
                    assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits));
                    assert_eq!($c(input(&values), output(&mut a[..3])), 3);
                    assert_eq!((last().expected, last().found), (4, 3));)+
                    for (len, status) in [(0, 5), (3, 7)] {
                        y = 99.0; assert_eq!($eval(RmChebSlice { ptr: ptr::null(), len }, 0.3, &mut y), status);
                        assert_eq!(y, 99.0); assert_eq!(text(&last().name), b"coeffs");
                    }
                    assert_eq!($eval(RmChebSlice { ptr: coeffs.as_ptr(), len: usize::MAX }, 0.3, &mut y), 1);
                    assert_eq!(text(&last().reason), b"is too long"); assert_eq!(text(&last().name), b"coeffs"); assert_eq!(y, 99.0);
                    assert_eq!($on(RmChebInterval { a: 2.0, b: 1.0 }, input(&coeffs), 1.5, &mut y), 1);
                    assert_eq!(text(&last().name), b"b"); assert_eq!(y, 99.0);
                    assert_eq!($on(iv, RmChebSlice { ptr: ptr::null(), len: 1 }, 1.0, ptr::null_mut()), 7);
                    assert_eq!(text(&last().name), b"out");
                    let saved = last(); assert_eq!(rm_cheb_last_error(ptr::null_mut()), 7); assert_eq!(last(), saved);
                    assert_eq!($eval(input(&coeffs), 0.3, ptr::null_mut()), 7); assert_eq!(text(&last().name), b"out");
                    let mut large = [0.0 as $t; 4098]; assert_eq!($first(output(&mut large)), 2);
                    assert_eq!((last().expected, last().found), (4097, 4098));
                    assert_eq!(run(|| panic!("boundary test")), 8);
                    assert_eq!(last(), RmChebError { status: 8, ..ZERO });
                    let e = error_record(&Error::InvalidInput { name: "abcdefghijklmnopqrstuvwxyz0123456789", reason: "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz0123456789" });
                    assert_eq!((text(&e.name).len(), text(&e.reason).len()), (27, 79));
                    assert_eq!((e.name[27], e.reason[79]), (0, 0));
                    assert_eq!($eval(input(&coeffs), 0.3, &mut y), 0); assert_eq!(last(), ZERO);
                }
            }
        };
    }
    cases!(double, f64, rm_cheb_chebyshev_points_first, rm_cheb_chebyshev_points_second, rm_cheb_eval_series, rm_cheb_eval_series_on, rm_cheb_values_to_coeffs => values_to_coeffs, rm_cheb_coeffs_to_values => coeffs_to_values, rm_cheb_values_first_to_coeffs => values_first_to_coeffs, rm_cheb_coeffs_to_values_first => coeffs_to_values_first);
    cases!(single, f32, rm_cheb_chebyshev_points_first_f32, rm_cheb_chebyshev_points_second_f32, rm_cheb_eval_series_f32, rm_cheb_eval_series_on_f32, rm_cheb_values_to_coeffs_f32 => values_to_coeffs, rm_cheb_coeffs_to_values_f32 => coeffs_to_values, rm_cheb_values_first_to_coeffs_f32 => values_first_to_coeffs, rm_cheb_coeffs_to_values_first_f32 => coeffs_to_values_first);
    // Given valid inputs, each C call must match all core output bits in both types.
    macro_rules! extended_cases {
        ($test:ident, $t:ty, $w1:ident, $w2:ident, $ev:ident, $ef:ident,
         $der:ident, $int:ident, $def:ident, $add:ident, $mul:ident, $eig:ident, $roots:ident) => {
            #[test]
            fn $test() {
                use ricemath_cheb as core;
                let bits = |a: &[$t], b: &[$t]| {
                    assert_eq!(a.len(), b.len());
                    for (a, b) in a.iter().zip(b) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                };
                let iv = RmChebInterval {
                    a: 0.0 as $t,
                    b: 4.0,
                };
                let ci = Interval::new(iv.a, iv.b).unwrap();
                let unit = RmChebInterval {
                    a: -1.0 as $t,
                    b: 1.0,
                };
                let c = [1.0 as $t, 4.0, 0.5];
                let mut a = [19.0 as $t; 5];
                let mut b = a;
                // SAFETY: all slices are valid and disjoint; scalar outputs are writable.
                unsafe {
                    for (export, reference) in [
                        (
                            $w1 as unsafe extern "C" fn(RmChebSliceMut<$t>) -> i32,
                            core::barycentric_weights_first::<$t> as fn(&mut [$t]) -> _,
                        ),
                        ($w2, core::barycentric_weights_second::<$t>),
                    ] {
                        assert_eq!(export(output(&mut a)), 0);
                        reference(&mut b).unwrap();
                        bits(&a, &b);
                    }
                    let values = [2.0 as $t, 5.0, 7.0];
                    let mut value = 19.0 as $t;
                    for (export, reference) in [
                        (
                            $ev as unsafe extern "C" fn(RmChebSlice<$t>, $t, *mut $t) -> i32,
                            core::barycentric_eval::<$t> as fn(&[$t], $t) -> _,
                        ),
                        ($ef, core::barycentric_eval_first::<$t>),
                    ] {
                        assert_eq!(export(input(&values), 0.25, &mut value), 0);
                        bits(&[value], &[reference(&values, 0.25).unwrap()]);
                    }
                    for (export, reference, n) in [
                        (
                            $der as unsafe extern "C" fn(
                                RmChebInterval<$t>,
                                RmChebSlice<$t>,
                                RmChebSliceMut<$t>,
                            ) -> i32,
                            core::derivative::<$t> as fn(Interval<$t>, &[$t], &mut [$t]) -> _,
                            3,
                        ),
                        ($int, core::integral::<$t>, 4),
                    ] {
                        assert_eq!(export(iv, input(&c), output(&mut a[..n])), 0);
                        reference(ci, &c, &mut b[..n]).unwrap();
                        bits(&a[..n], &b[..n]);
                    }
                    assert_eq!($def(iv, input(&c), &mut value), 0);
                    bits(&[value], &[core::definite_integral(ci, &c).unwrap()]);
                    for (export, reference, rhs, n) in [
                        (
                            $add as unsafe extern "C" fn(
                                RmChebSlice<$t>,
                                RmChebSlice<$t>,
                                RmChebSliceMut<$t>,
                            ) -> i32,
                            core::series_add::<$t> as fn(&[$t], &[$t], &mut [$t]) -> _,
                            &[3.0 as $t][..],
                            2,
                        ),
                        ($mul, core::series_multiply::<$t>, &[3.0 as $t, 0.5][..], 3),
                    ] {
                        let lhs = [1.0 as $t, 2.0];
                        assert_eq!(export(input(&lhs), input(rhs), output(&mut a[..n])), 0);
                        reference(&lhs, rhs, &mut b[..n]).unwrap();
                        bits(&a[..n], &b[..n]);
                    }
                    let mut h = [0.0 as $t, -1.0, 1.0, 0.0];
                    let mut hc = h;
                    let mut re = [19.0 as $t; 2];
                    let mut im = re;
                    let mut rc = re;
                    let mut ic = re;
                    assert_eq!($eig(output(&mut h), 2, output(&mut re), output(&mut im)), 0);
                    core::hessenberg_eigenvalues(&mut hc, 2, &mut rc, &mut ic).unwrap();
                    bits(&h, &hc);
                    bits(&re, &rc);
                    bits(&im, &ic);
                    assert_eq!(re, [0.0, 0.0]);
                    assert_eq!(im, [-1.0, 1.0]);
                    let mut work = [19.0 as $t; 8];
                    let mut wc = work;
                    let mut count = 19;
                    for (coeffs, expected) in
                        [(&[0.25 as $t, 1.0][..], 1), (&[0.0 as $t, 0.0, 1.0][..], 2)]
                    {
                        assert_eq!(
                            $roots(
                                unit,
                                input(coeffs),
                                output(&mut a),
                                output(&mut work),
                                &mut count
                            ),
                            0
                        );
                        let n = core::roots(Interval::unit(), coeffs, &mut b, &mut wc).unwrap();
                        assert_eq!(count, expected);
                        assert_eq!(count, n);
                        bits(&a[..n], &b[..n]);
                        bits(&work, &wc);
                    }
                    // Given invalid inputs, the C status and record must match the core error.
                    macro_rules! error {
                        ($call:expr, $core:expr, $status:expr, $name:expr) => {
                            assert_eq!($call, $status);
                            assert_eq!(last(), error_record(&$core.unwrap_err()));
                            assert_eq!(text(&last().name), ($name).as_bytes());
                        };
                    }
                    error!(
                        $der(iv, input(&c), output(&mut a[..2])),
                        core::derivative(ci, &c, &mut b[..2]),
                        3,
                        "out"
                    );
                    assert_eq!((last().expected, last().found), (3, 2));
                    let t2 = [0.0 as $t, 0.0, 1.0];
                    error!(
                        $roots(
                            unit,
                            input(&t2),
                            output(&mut a),
                            output(&mut work[..1]),
                            &mut count
                        ),
                        core::roots(Interval::unit(), &t2, &mut b, &mut wc[..1]),
                        4,
                        "work"
                    );
                    assert_eq!(last().expected, 8);
                    assert_eq!(count, 2);
                    let zero = [0.0 as $t; 2];
                    error!(
                        $roots(
                            unit,
                            input(&zero),
                            output(&mut a),
                            output(&mut work),
                            &mut count
                        ),
                        core::roots(Interval::unit(), &zero, &mut b, &mut wc),
                        1,
                        "coeffs"
                    );
                    let before = a;
                    let wb = work;
                    assert_eq!(
                        $roots(
                            unit,
                            input(&t2),
                            output(&mut a),
                            output(&mut work),
                            ptr::null_mut()
                        ),
                        7
                    );
                    assert_eq!(text(&last().name), b"count");
                    bits(&a, &before);
                    bits(&work, &wb);
                    // Null count wins over an invalid input pointer and interval.
                    assert_eq!(
                        $roots(
                            iv,
                            RmChebSlice {
                                ptr: ptr::null(),
                                len: 3
                            },
                            output(&mut a),
                            output(&mut work),
                            ptr::null_mut()
                        ),
                        7
                    );
                    for n in [0, 257] {
                        error!(
                            $eig(output(&mut h), n, output(&mut re), output(&mut im)),
                            core::hessenberg_eigenvalues(&mut hc, n, &mut rc, &mut ic),
                            if n == 0 { 5 } else { 2 },
                            if n == 0 { "h" } else { "n" }
                        );
                    }
                    error!(
                        $mul(
                            input(&c),
                            input(&c),
                            RmChebSliceMut {
                                ptr: ptr::null_mut(),
                                len: 0
                            }
                        ),
                        core::series_multiply(&c, &c, &mut []),
                        5,
                        "out"
                    );
                    value = 19.0;
                    error!(
                        $ev(input(&values), <$t>::NAN, &mut value),
                        core::barycentric_eval(&values, <$t>::NAN),
                        1,
                        "x"
                    );
                    assert_eq!(value.to_bits(), (19.0 as $t).to_bits());
                }
            }
        };
    }
    extended_cases!(
        extended_double,
        f64,
        rm_cheb_barycentric_weights_first,
        rm_cheb_barycentric_weights_second,
        rm_cheb_barycentric_eval,
        rm_cheb_barycentric_eval_first,
        rm_cheb_derivative,
        rm_cheb_integral,
        rm_cheb_definite_integral,
        rm_cheb_series_add,
        rm_cheb_series_multiply,
        rm_cheb_hessenberg_eigenvalues,
        rm_cheb_roots
    );
    extended_cases!(
        extended_single,
        f32,
        rm_cheb_barycentric_weights_first_f32,
        rm_cheb_barycentric_weights_second_f32,
        rm_cheb_barycentric_eval_f32,
        rm_cheb_barycentric_eval_first_f32,
        rm_cheb_derivative_f32,
        rm_cheb_integral_f32,
        rm_cheb_definite_integral_f32,
        rm_cheb_series_add_f32,
        rm_cheb_series_multiply_f32,
        rm_cheb_hessenberg_eigenvalues_f32,
        rm_cheb_roots_f32
    );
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
        let names = "ok invalid_input too_large length_mismatch slice_too_short empty_slice no_convergence null_pointer panic unknown_error";
        for (i, s) in names.split_whitespace().enumerate() {
            // SAFETY: the function returns a static zero-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_cheb_status_name(i as i32)) }
                    .to_str()
                    .unwrap(),
                s
            );
        }
        // SAFETY: both functions return static zero-terminated strings.
        unsafe {
            assert_eq!(CStr::from_ptr(rm_cheb_status_name(99)), c"unknown");
            assert_eq!(
                CStr::from_ptr(rm_cheb_version()).to_str().unwrap(),
                ricemath_cheb::VERSION
            );
        }
    }
}
