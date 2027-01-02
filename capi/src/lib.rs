//! C boundary for Chebyshev routines.
use core::{
    ffi::{c_char, c_void},
    mem::size_of,
    panic::AssertUnwindSafe,
};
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
/// The `expected` size is valid.
pub const RM_CHEB_DETAIL_EXPECTED: u32 = 1;
/// The `found` size is valid.
pub const RM_CHEB_DETAIL_FOUND: u32 = 2;
/// The `index` is valid.
pub const RM_CHEB_DETAIL_INDEX: u32 = 4;
/// The `expected_value` is valid.
pub const RM_CHEB_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The `found_value` is valid.
pub const RM_CHEB_DETAIL_FOUND_VALUE: u32 = 16;

/// Error details for caller-owned storage, shared by f64 and f32 calls.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmChebErrorDetail {
    /// The complete error code, including the argument position.
    pub code: i32,
    /// The bits that mark valid number fields. Other number fields are zero.
    pub set: u32,
    /// The expected size or size limit.
    pub expected: u64,
    /// The size given by the caller.
    pub found: u64,
    /// The element index, reserved for future use.
    pub index: u64,
    /// The expected value, reserved for future use.
    pub expected_value: f64,
    /// The value given, reserved for future use.
    pub found_value: f64,
    /// The core field name as zero-terminated UTF-8, at most 31 bytes.
    pub field: [c_char; 32],
    /// The core reason as zero-terminated UTF-8, at most 127 bytes.
    pub reason: [c_char; 128],
}

/// A small error value with the core name, reason, and optional sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
}

/// Convert a core error without changing its field name or reason.
///
/// # Usage
/// Pass the C argument names in order, without the detail argument.
///
/// # Examples
/// ```
/// use ricemath_cheb::Error;
/// use ricemath_cheb_capi::fault_of;
/// let detail = fault_of(&Error::EmptySlice { name: "coeffs" }, &["coeffs"]).detail();
/// assert_eq!(detail.code, 261);
/// ```
///
/// # See also
/// [`Fault::detail`], [`rm_cheb_error_kind`].
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason, expected, found) = match *e {
        Error::InvalidInput { name, reason } => (name, reason, None, None),
        Error::TooLarge { name, value, max } => (name, "", Some(max), Some(value)),
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => (name, "", Some(expected), Some(found)),
        Error::SliceTooShort {
            name,
            needed,
            found,
        } => (name, "", Some(needed), Some(found)),
        Error::EmptySlice { name } => (name, "", None, None),
        Error::NoConvergence { reason } => ("", reason, None, None),
        _ => {
            return Fault {
                code: RM_CHEB_UNKNOWN_ERROR,
                field: "",
                reason: "",
                expected: None,
                found: None,
            };
        }
    };
    Fault {
        code: error_code(error_status(e), field, inputs),
        field,
        reason,
        expected: expected.and_then(|n| u64::try_from(n).ok()),
        found: found.and_then(|n| u64::try_from(n).ok()),
    }
}

fn detail_text_bytes<const N: usize>(text: &str) -> [c_char; N] {
    let mut out = [0; N];
    let len = text
        .char_indices()
        .map(|(i, _)| i)
        .chain(core::iter::once(text.len()))
        .take_while(|&i| i < N)
        .last()
        .unwrap_or(0);
    for (slot, byte) in out.iter_mut().zip(text.bytes()).take(len) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    out
}

impl Fault {
    /// Build a zero-filled C detail value with valid size bits and UTF-8 text.
    ///
    /// # Usage
    /// Copy the returned value into caller-owned storage.
    ///
    /// # Examples
    /// See [`fault_of`].
    ///
    /// # See also
    /// [`RmChebErrorDetail`], [`fault_of`].
    #[must_use]
    pub fn detail(&self) -> RmChebErrorDetail {
        let mut detail = RmChebErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        if let Some(n) = self.expected {
            detail.expected = n;
            detail.set |= RM_CHEB_DETAIL_EXPECTED;
        }
        if let Some(n) = self.found {
            detail.found = n;
            detail.set |= RM_CHEB_DETAIL_FOUND;
        }
        detail.field = detail_text_bytes(self.field);
        detail.reason = detail_text_bytes(self.reason);
        detail
    }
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
/// A function of the caller.
///
/// The library calls `f(t, ctx)` with the `ctx` of the call.
/// `ctx` may be null.
/// The function must not unwind.
/// A value that is not finite stops the routine with [`RM_CHEB_INVALID_INPUT`] at argument `f` (the rule of the core).
/// The function may call the library again.
pub type RmChebFn<T> = Option<unsafe extern "C" fn(t: T, ctx: *mut c_void) -> T>;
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
fn error_code(kind: i32, name: &str, args: &[&str]) -> i32 {
    let name = if matches!(name, "a" | "b") && args.contains(&"interval") {
        "interval"
    } else if args.starts_with(&["f", "g"]) && matches!(name, "a" | "b") {
        if name == "a" { "f" } else { "g" }
    } else {
        name
    };
    let position = args.iter().position(|&arg| arg == name);
    kind + position
        .and_then(|p| i32::try_from(p + 1).ok())
        .unwrap_or(0)
        * 256
}
fn run(args: &[&str], f: impl FnOnce() -> Boundary) -> Result<(), Fault> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(Failure::Core(e))) => Err(fault_of(&e, args)),
        Ok(Err(Failure::Null(name))) => Err(Fault {
            code: error_code(RM_CHEB_NULL_POINTER, name, args),
            field: name,
            reason: "the pointer is null",
            expected: None,
            found: None,
        }),
        Err(_) => Err(Fault {
            code: RM_CHEB_PANIC,
            field: "",
            reason: "the library had an internal error",
            expected: None,
            found: None,
        }),
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmChebErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: RM_CHEB_OK,
        field: "",
        reason: "",
        expected: None,
        found: None,
    });
    if !detail.is_null() {
        // SAFETY: the export caller guarantees aligned, writable, disjoint detail storage.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}
/// Return the kind carried by a complete error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cheb_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static, zero-terminated name of the kind in a code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cheb_error_kind_name(code: i32) -> *const c_char {
    rm_cheb_status_name(rm_cheb_error_kind(code))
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
unsafe fn interpolate<T: Float>(
    f: fn(&[T], T) -> Core<T>,
    values: RmChebSlice<T>,
    x: T,
    out: *mut T,
) -> Boundary {
    let value = || {
        // SAFETY: the export caller guarantees valid input storage.
        let values = unsafe { read(values, "values")? };
        Ok(f(values, x)?)
    };
    // SAFETY: the export caller guarantees valid scalar storage.
    unsafe { scalar(out, value) }
}
unsafe fn calculus<T: Float>(
    f: fn(Interval<T>, &[T], &mut [T]) -> Core,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees valid input storage.
    let c = unsafe { read(coeffs, "coeffs")? };
    // SAFETY: the export caller guarantees writable storage disjoint from the input.
    let o = unsafe { write(out, "out")? };
    f(Interval::new(iv.a, iv.b)?, c, o).map_err(Into::into)
}
unsafe fn definite<T: Float>(
    f: fn(Interval<T>, &[T]) -> Core<T>,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    out: *mut T,
) -> Boundary {
    let value = || {
        // SAFETY: the export caller guarantees valid input storage.
        let c = unsafe { read(coeffs, "coeffs")? };
        Ok(f(Interval::new(iv.a, iv.b)?, c)?)
    };
    // SAFETY: the export caller guarantees valid scalar storage.
    unsafe { scalar(out, value) }
}
unsafe fn algebra<T: Float>(
    f: fn(&[T], &[T], &mut [T]) -> Core,
    a: RmChebSlice<T>,
    b: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees valid input storage.
    let a = unsafe { read(a, "a")? };
    // SAFETY: the export caller guarantees valid input storage.
    let b = unsafe { read(b, "b")? };
    // SAFETY: the export caller guarantees writable storage disjoint from the inputs.
    let out = unsafe { write(out, "out")? };
    f(a, b, out).map_err(Into::into)
}
unsafe fn eigen<T: Float>(
    f: fn(&mut [T], usize, &mut [T], &mut [T]) -> Core,
    h: RmChebSliceMut<T>,
    n: usize,
    re: RmChebSliceMut<T>,
    im: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees writable storage that does not overlap.
    let h = unsafe { write(h, "h")? };
    // SAFETY: the export caller guarantees writable storage that does not overlap.
    let re = unsafe { write(re, "re")? };
    // SAFETY: the export caller guarantees writable storage that does not overlap.
    let im = unsafe { write(im, "im")? };
    f(h, n, re, im).map_err(Into::into)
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
    // SAFETY: the export caller guarantees valid input storage.
    let c = unsafe { read(coeffs, "coeffs")? };
    // SAFETY: the export caller guarantees writable storage disjoint from the input.
    let o = unsafe { write(out, "out")? };
    // SAFETY: the export caller guarantees writable storage disjoint from the others.
    let w = unsafe { write(work, "work")? };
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
Each slice must point to len valid values; a null pointer is permitted for length zero. Nonempty slices must be aligned and live. Output, work, and in-out slices must be writable and must not overlap any other slice of the call. Scalar outputs must be aligned and writable when nonnull.
`detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument (not checked).
A thread or task uses its own struct for each call in progress.
A callback that calls the library again uses a different struct.
The outer struct is written once, at the end of the outer call.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: exports!(@ty $kind, $t),)* detail: *mut RmChebErrorDetail) -> i32 {
            // SAFETY: the C caller guarantees the documented storage requirements.
            let result = run(&[$(stringify!($arg)),*], || unsafe { exports!(@call $helper, $core, $($arg),* $(, $names)?) });
            finish(result, detail)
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
/// Write the batch result of `eval_series`: `out` gets one value for each point of `xs`.
/// An invalid point gets NaN; `bad_index` (when not null) gets the first such index.
/// `xs.len` and `out.len` must be equal.
///
/// # Safety
/// Each slice must point to len valid values; `out` must be writable and not overlap another
/// slice. `bad_index` is null, or aligned and writable. `detail` is null, or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cheb_eval_series_batch(
    coeffs: RmChebSlice<f64>,
    xs: RmChebSlice<f64>,
    out: RmChebSliceMut<f64>,
    bad_index: *mut usize,
    detail: *mut RmChebErrorDetail,
) -> i32 {
    let result = run(&["coeffs", "xs", "out", "bad_index"], || {
        // SAFETY: the C caller guarantees the documented storage requirements.
        let c = unsafe { read(coeffs, "coeffs") }?;
        // SAFETY: as above.
        let x = unsafe { read(xs, "xs") }?;
        // SAFETY: as above.
        let o = unsafe { write(out, "out") }?;
        batch_done(ricemath_cheb::batch::eval_series_batch(c, x, o), bad_index)
    });
    finish(result, detail)
}
/// Write the batch result of `eval_series_on`. See `rm_cheb_eval_series_batch`.
///
/// # Safety
/// As `rm_cheb_eval_series_batch`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cheb_eval_series_on_batch(
    interval: RmChebInterval<f64>,
    coeffs: RmChebSlice<f64>,
    ts: RmChebSlice<f64>,
    out: RmChebSliceMut<f64>,
    bad_index: *mut usize,
    detail: *mut RmChebErrorDetail,
) -> i32 {
    let result = run(&["interval", "coeffs", "ts", "out", "bad_index"], || {
        // SAFETY: the C caller guarantees the documented storage requirements.
        let c = unsafe { read(coeffs, "coeffs") }?;
        // SAFETY: as above.
        let t = unsafe { read(ts, "ts") }?;
        // SAFETY: as above.
        let o = unsafe { write(out, "out") }?;
        let iv = Interval::new(interval.a, interval.b)?;
        batch_done(
            ricemath_cheb::batch::eval_series_on_batch(iv, c, t, o),
            bad_index,
        )
    });
    finish(result, detail)
}
fn batch_done(r: Result<(), ricemath_cheb::batch::BatchError>, bad_index: *mut usize) -> Boundary {
    match r {
        Ok(()) => Ok(()),
        Err(e) => {
            if let (Some(i), false) = (e.index, bad_index.is_null()) {
                // SAFETY: the export caller guarantees writable storage when nonnull.
                unsafe { bad_index.write(i) };
            }
            Err(e.error.into())
        }
    }
}
// Eight more series routines. Their cores are reached by module path, so they have a macro of their own.
unsafe fn monomial_work<T: Float>(
    f: fn(&[T], &mut [T], &mut [T]) -> Core,
    coeffs: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
    work: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees valid input storage.
    let c = unsafe { read(coeffs, "coeffs")? };
    // SAFETY: the export caller guarantees writable storage disjoint from the input.
    let o = unsafe { write(out, "out")? };
    // SAFETY: the export caller guarantees writable storage disjoint from the others.
    let w = unsafe { write(work, "work")? };
    f(c, o, w).map_err(Into::into)
}
unsafe fn point_value<T: Float>(
    f: fn(Interval<T>, &[T], T) -> Core<T>,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    t: T,
    out: *mut T,
) -> Boundary {
    let value = || {
        // SAFETY: the export caller guarantees valid input storage.
        let c = unsafe { read(coeffs, "coeffs")? };
        Ok(f(Interval::new(iv.a, iv.b)?, c, t)?)
    };
    // SAFETY: the export caller guarantees valid scalar storage.
    unsafe { scalar(out, value) }
}
unsafe fn derivative_order<T: Float>(
    f: fn(Interval<T>, &[T], usize, &mut [T]) -> Core,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    m: usize,
    out: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the export caller guarantees valid input storage.
    let c = unsafe { read(coeffs, "coeffs")? };
    // SAFETY: the export caller guarantees writable storage disjoint from the input.
    let o = unsafe { write(out, "out")? };
    f(Interval::new(iv.a, iv.b)?, c, m, o).map_err(Into::into)
}
unsafe fn between<T: Float>(
    f: fn(Interval<T>, &[T], T, T) -> Core<T>,
    iv: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    u: T,
    v: T,
    out: *mut T,
) -> Boundary {
    let value = || {
        // SAFETY: the export caller guarantees valid input storage.
        let c = unsafe { read(coeffs, "coeffs")? };
        Ok(f(Interval::new(iv.a, iv.b)?, c, u, v)?)
    };
    // SAFETY: the export caller guarantees valid scalar storage.
    unsafe { scalar(out, value) }
}
type ConstructRoutine<T> = fn(&[T], &[T], &mut [T], &mut [T]) -> Core;
unsafe fn construct_series<T: Float>(
    f: ConstructRoutine<T>,
    a: RmChebSlice<T>,
    b: RmChebSlice<T>,
    coeffs: RmChebSliceMut<T>,
    work: RmChebSliceMut<T>,
    names: (&'static str, &'static str),
) -> Boundary {
    // SAFETY: the caller guarantees live input storage.
    let a = unsafe { read(a, names.0)? };
    // SAFETY: the caller guarantees live input storage.
    let b = unsafe { read(b, names.1)? };
    // SAFETY: the caller guarantees writable storage disjoint from the inputs.
    let coeffs = unsafe { write(coeffs, "coeffs")? };
    // SAFETY: the caller guarantees writable storage disjoint from the other arrays.
    let work = unsafe { write(work, "work")? };
    f(a, b, coeffs, work).map_err(Into::into)
}
type ExtremaRoutine<T> = fn(Interval<T>, &[T], &mut [T]) -> Core<[T; 4]>;
unsafe fn extrema<T: Float>(
    f: ExtremaRoutine<T>,
    interval: RmChebInterval<T>,
    coeffs: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
    work: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the caller guarantees writable output storage.
    let out = unsafe { write(out, "out")? };
    if out.len() != 4 {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: 4,
            found: out.len(),
        }
        .into());
    }
    // SAFETY: the caller guarantees live input storage disjoint from the output.
    let coeffs = unsafe { read(coeffs, "coeffs")? };
    // SAFETY: the caller guarantees writable work storage disjoint from other arrays.
    let work = unsafe { write(work, "work")? };
    let result = f(Interval::new(interval.a, interval.b)?, coeffs, work)?;
    out.copy_from_slice(&result);
    Ok(())
}
macro_rules! more_exports {
    ($name:ident, $single:ident, $helper:ident, $core:path, ($($arg:ident : $kind:ident),*) $(, $names:expr)?) => {
        more_exports!(@one $name, f64, $helper, $core, ($($arg:$kind),*) $(, $names)?);
        more_exports!(@one $single, f32, $helper, $core, ($($arg:$kind),*) $(, $names)?);
    };
    (@one $name:ident, $t:ty, $helper:ident, $core:path, ($($arg:ident:$kind:ident),*) $(, $names:expr)?) => {
        #[doc = concat!("Call the core routine `", stringify!($core), "`.

# Safety
Each slice must point to len valid values; a null pointer is permitted for length zero. Nonempty slices must be aligned and live. Output, work, and in-out slices must be writable and must not overlap any other slice of the call. Scalar outputs must be aligned and writable when nonnull.
`detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument (not checked).
A thread or task uses its own struct for each call in progress.
A callback that calls the library again uses a different struct.
The outer struct is written once, at the end of the outer call.")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: exports!(@ty $kind, $t),)* detail: *mut RmChebErrorDetail) -> i32 {
            // SAFETY: the C caller guarantees the documented storage requirements.
            let result = run(&[$(stringify!($arg)),*], || unsafe { $helper($core, $($arg,)* $($names)?) });
            finish(result, detail)
        }
    };
}
more_exports!(rm_cheb_series_multiply_x, rm_cheb_series_multiply_x_f32, transform, ricemath_cheb::algebra::series_multiply_x, (coeffs:S, out:M), ("coeffs", "out"));
more_exports!(rm_cheb_series_from_monomial, rm_cheb_series_from_monomial_f32, transform, ricemath_cheb::algebra::series_from_monomial, (a:S, out:M), ("a", "out"));
more_exports!(rm_cheb_series_to_monomial, rm_cheb_series_to_monomial_f32, monomial_work, ricemath_cheb::algebra::series_to_monomial, (coeffs:S, out:M, work:M));
more_exports!(rm_cheb_derivative_at, rm_cheb_derivative_at_f32, point_value, ricemath_cheb::calculus::derivative_at, (interval:I, coeffs:S, t:V, out:O));
more_exports!(rm_cheb_derivative_n, rm_cheb_derivative_n_f32, derivative_order, ricemath_cheb::calculus::derivative_n, (interval:I, coeffs:S, m:N, out:M));
more_exports!(rm_cheb_integral_between, rm_cheb_integral_between_f32, between, ricemath_cheb::calculus::integral_between, (interval:I, coeffs:S, u:V, v:V, out:O));
more_exports!(rm_cheb_clenshaw_curtis_weights, rm_cheb_clenshaw_curtis_weights_f32, points, ricemath_cheb::calculus::clenshaw_curtis_weights, (out:M));
more_exports!(rm_cheb_fejer_weights, rm_cheb_fejer_weights_f32, points, ricemath_cheb::calculus::fejer_weights, (out:M));
type UncertainRoutine<T> = fn(&[T], &[T], &mut [T], &mut [T]) -> Core;
unsafe fn uncertain<T: Float>(
    f: UncertainRoutine<T>,
    a: RmChebSlice<T>,
    std_dev: RmChebSlice<T>,
    out: RmChebSliceMut<T>,
    out_std: RmChebSliceMut<T>,
    names: (&'static str, &'static str),
) -> Boundary {
    // SAFETY: the caller guarantees live input storage.
    let a = unsafe { read(a, names.0)? };
    // SAFETY: the caller guarantees live input storage.
    let sd = unsafe { read(std_dev, "std_dev")? };
    // SAFETY: the caller guarantees writable storage disjoint from the inputs.
    let out = unsafe { write(out, names.1)? };
    // SAFETY: the caller guarantees writable storage disjoint from the other arrays.
    let out_std = unsafe { write(out_std, "out_std")? };
    f(a, sd, out, out_std).map_err(Into::into)
}
type EvalURoutine<T> = fn(&[T], &[T], T) -> Core<(T, T)>;
unsafe fn eval_u<T: Float>(
    f: EvalURoutine<T>,
    coeffs: RmChebSlice<T>,
    std_dev: RmChebSlice<T>,
    x: T,
    out: *mut T,
    out_std: *mut T,
) -> Boundary {
    if out.is_null() {
        return Err(Failure::Null("out"));
    }
    if out_std.is_null() {
        return Err(Failure::Null("out_std"));
    }
    // SAFETY: the caller guarantees live input storage.
    let c = unsafe { read(coeffs, "coeffs")? };
    // SAFETY: the caller guarantees live input storage.
    let sd = unsafe { read(std_dev, "std_dev")? };
    let (v, s) = f(c, sd, x)?;
    // SAFETY: the caller guarantees writable scalar storage.
    unsafe { out.write(v) };
    // SAFETY: the caller guarantees writable scalar storage.
    unsafe { out_std.write(s) };
    Ok(())
}
type AmplitudeRoutine<T> = fn(T, T, T, T) -> Core<(T, T, T, T)>;
unsafe fn amplitude<T: Float>(
    f: AmplitudeRoutine<T>,
    re: T,
    re_std: T,
    im: T,
    im_std: T,
    out: RmChebSliceMut<T>,
) -> Boundary {
    // SAFETY: the caller guarantees writable output storage.
    let out = unsafe { write(out, "out")? };
    if out.len() != 4 {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: 4,
            found: out.len(),
        }
        .into());
    }
    let r = f(re, re_std, im, im_std)?;
    out.copy_from_slice(&[r.0, r.1, r.2, r.3]);
    Ok(())
}
/// Write the work length that the fast transforms need for `n` samples (f64).
///
/// # Safety
/// `out` is null, or aligned and valid for a write. `detail` is null, or aligned and valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cheb_fast_work_len(
    n: usize,
    out: *mut usize,
    detail: *mut RmChebErrorDetail,
) -> i32 {
    let result = run(&["n", "out"], || {
        if out.is_null() {
            return Err(Failure::Null("out"));
        }
        let v = ricemath_cheb::transform::fast_work_len::<f64>(n)?;
        // SAFETY: the caller guarantees writable storage.
        unsafe { out.write(v) };
        Ok(())
    });
    finish(result, detail)
}
/// Write the work length that the fast transforms need for `n` samples (f32).
///
/// # Safety
/// `out` is null, or aligned and valid for a write. `detail` is null, or aligned and valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cheb_fast_work_len_f32(
    n: usize,
    out: *mut usize,
    detail: *mut RmChebErrorDetail,
) -> i32 {
    let result = run(&["n", "out"], || {
        if out.is_null() {
            return Err(Failure::Null("out"));
        }
        let v = ricemath_cheb::transform::fast_work_len::<f32>(n)?;
        // SAFETY: the caller guarantees writable storage.
        unsafe { out.write(v) };
        Ok(())
    });
    finish(result, detail)
}
more_exports!(rm_cheb_values_to_coeffs_fast, rm_cheb_values_to_coeffs_fast_f32, monomial_work, ricemath_cheb::transform::values_to_coeffs_fast, (values:S, coeffs:M, work:M));
more_exports!(rm_cheb_values_first_to_coeffs_fast, rm_cheb_values_first_to_coeffs_fast_f32, monomial_work, ricemath_cheb::transform::values_first_to_coeffs_fast, (values:S, coeffs:M, work:M));
more_exports!(rm_cheb_coeffs_to_values_fast, rm_cheb_coeffs_to_values_fast_f32, monomial_work, ricemath_cheb::transform::coeffs_to_values_fast, (coeffs:S, values:M, work:M));
more_exports!(rm_cheb_coeffs_to_values_first_fast, rm_cheb_coeffs_to_values_first_fast_f32, monomial_work, ricemath_cheb::transform::coeffs_to_values_first_fast, (coeffs:S, values:M, work:M));
more_exports!(rm_cheb_values_to_coeffs_u, rm_cheb_values_to_coeffs_u_f32, uncertain, ricemath_cheb::uncertainty::values_to_coeffs_u, (values:S, std_dev:S, coeffs:M, coeffs_std:M), ("values", "coeffs"));
more_exports!(rm_cheb_coeffs_to_values_u, rm_cheb_coeffs_to_values_u_f32, uncertain, ricemath_cheb::uncertainty::coeffs_to_values_u, (coeffs:S, std_dev:S, values:M, values_std:M), ("coeffs", "values"));
more_exports!(rm_cheb_eval_series_u, rm_cheb_eval_series_u_f32, eval_u, ricemath_cheb::uncertainty::eval_series_u, (coeffs:S, std_dev:S, x:V, out:O, out_std:O));
more_exports!(rm_cheb_amplitude_phase, rm_cheb_amplitude_phase_f32, amplitude, ricemath_cheb::uncertainty::amplitude_phase, (re:V, re_std:V, im:V, im_std:V, out:M));
fn require_fn<T>(f: RmChebFn<T>) -> Result<unsafe extern "C" fn(T, *mut c_void) -> T, Failure> {
    f.ok_or(Failure::Null("f"))
}
fn c_closure<T>(
    f: unsafe extern "C" fn(T, *mut c_void) -> T,
    ctx: *mut c_void,
) -> impl FnMut(T) -> T {
    move |t| {
        // SAFETY: the C caller guarantees `f` is safe to call with `ctx` for each `t` in the interval.
        unsafe { f(t, ctx) }
    }
}
more_exports!(rm_cheb_barycentric_derivative, rm_cheb_barycentric_derivative_f32, interpolate, ricemath_cheb::barycentric::barycentric_derivative, (values:S, x:V, out:O));
more_exports!(rm_cheb_barycentric_derivative_first, rm_cheb_barycentric_derivative_first_f32, interpolate, ricemath_cheb::barycentric::barycentric_derivative_first, (values:S, x:V, out:O));
more_exports!(rm_cheb_series_extrema, rm_cheb_series_extrema_f32, extrema, ricemath_cheb::roots::series_extrema, (interval:I, coeffs:S, out:M, work:M));
more_exports!(rm_cheb_series_quotient, rm_cheb_series_quotient_f32, construct_series, ricemath_cheb::construct::series_quotient, (a:S, b:S, coeffs:M, work:M), ("a", "b"));
more_exports!(rm_cheb_series_compose, rm_cheb_series_compose_f32, construct_series, ricemath_cheb::construct::series_compose, (f:S, g:S, coeffs:M, work:M), ("f", "g"));
unsafe fn apply_fn<T, F, R>(
    interval: RmChebInterval<T>,
    coeffs: RmChebSliceMut<T>,
    work: RmChebSliceMut<T>,
    f: F,
    call: impl FnOnce(F, Interval<T>, &mut [T], &mut [T]) -> Core<R>,
) -> Boundary<R>
where
    T: Float,
    F: FnMut(T) -> T,
{
    // SAFETY: the export caller guarantees writable slices that do not overlap.
    let coeffs = unsafe { write(coeffs, "coeffs")? };
    // SAFETY: the export caller guarantees writable slices that do not overlap.
    let work = unsafe { write(work, "work")? };
    call(f, Interval::new(interval.a, interval.b)?, coeffs, work).map_err(Into::into)
}
macro_rules! callback_export {
    ($name:ident, $t:ty, fixed) => {
        /// Calls `construct::from_fn` with the closure `|t| f(t, ctx)`.
        ///
        /// A null `f` returns [`RM_CHEB_NULL_POINTER`] with the name `f`, before any call of `f`.
        ///
        /// # Safety
        ///
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument (not checked).
        /// A thread or task uses its own struct for each call in progress.
        /// A callback that calls the library again uses a different struct.
        /// The outer struct is written once, at the end of the outer call.
        /// `f` must be safe to call with `ctx` for each `t` in the interval.
        /// `coeffs` and `work` must point to `len` values each and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            f: RmChebFn<$t>,
            ctx: *mut c_void,
            interval: RmChebInterval<$t>,
            coeffs: RmChebSliceMut<$t>,
            work: RmChebSliceMut<$t>,
            detail: *mut RmChebErrorDetail,
        ) -> i32 {
            let result = run(&["f", "ctx", "interval", "coeffs", "work"], || {
                let f = require_fn(f)?;
                let closure = c_closure(f, ctx);
                // SAFETY: the C caller guarantees writable slices that do not overlap.
                unsafe {
                    apply_fn(interval, coeffs, work, closure, |g, iv, c, w| {
                        ricemath_cheb::construct::from_fn(g, iv, c, w)
                    })
                }
            });
            finish(result, detail)
        }
    };
    ($name:ident, $t:ty, adaptive) => {
        /// Calls `adaptive::from_fn_adaptive` with the closure `|t| f(t, ctx)`.
        ///
        /// A null `f` returns [`RM_CHEB_NULL_POINTER`] with the name `f`.
        /// A null `len` returns [`RM_CHEB_NULL_POINTER`] with the name `len`.
        /// Both checks run before any call of `f`.
        /// The library writes `*len` with the length `L` only when the status is 0.
        /// On [`RM_CHEB_NO_CONVERGENCE`], the coefficients of the largest size stay in `coeffs`.
        ///
        /// # Safety
        ///
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not overlap another argument (not checked).
        /// A thread or task uses its own struct for each call in progress.
        /// A callback that calls the library again uses a different struct.
        /// The outer struct is written once, at the end of the outer call.
        /// `f` must be safe to call with `ctx` for each `t` in the interval.
        /// `coeffs` and `work` must point to `len` values each and must not overlap.
        /// A nonnull `len` must be aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            f: RmChebFn<$t>,
            ctx: *mut c_void,
            interval: RmChebInterval<$t>,
            tol: $t,
            coeffs: RmChebSliceMut<$t>,
            work: RmChebSliceMut<$t>,
            len: *mut usize,
            detail: *mut RmChebErrorDetail,
        ) -> i32 {
            let result = run(
                &["f", "ctx", "interval", "tol", "coeffs", "work", "len"],
                || {
                    let f = require_fn(f)?;
                    if len.is_null() {
                        return Err(Failure::Null("len"));
                    }
                    let closure = c_closure(f, ctx);
                    // SAFETY: the C caller guarantees writable slices that do not overlap.
                    let n = unsafe {
                        apply_fn(interval, coeffs, work, closure, |g, iv, c, w| {
                            ricemath_cheb::adaptive::from_fn_adaptive(g, iv, tol, c, w)
                        })?
                    };
                    // SAFETY: `len` is nonnull and the caller guarantees storage for one usize.
                    unsafe { len.write(n) };
                    Ok(())
                },
            );
            finish(result, detail)
        }
    };
}
callback_export!(rm_cheb_from_fn, f64, fixed);
callback_export!(rm_cheb_from_fn_f32, f32, fixed);
callback_export!(rm_cheb_from_fn_adaptive, f64, adaptive);
callback_export!(rm_cheb_from_fn_adaptive_f32, f32, adaptive);
/// The result of a minimax call, in C layout (double).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmChebMinimax {
    /// The levelled error `|E|`, a lower bound of the best error.
    pub levelled_error: f64,
    /// The largest measured weighted error, an upper bound of the best error.
    pub max_error: f64,
    /// The number of solves of the reference system.
    pub iterations: usize,
    /// 0 for converged, 1 for the rounding limit.
    pub status: i32,
}
/// The result of a minimax call, in C layout (float).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmChebMinimaxF32 {
    /// The levelled error `|E|`, a lower bound of the best error.
    pub levelled_error: f32,
    /// The largest measured weighted error, an upper bound of the best error.
    pub max_error: f32,
    /// The number of solves of the reference system.
    pub iterations: usize,
    /// 0 for converged, 1 for the rounding limit.
    pub status: i32,
}
/// Writes the length of the work space of `minimax` for a degree to `*len`.
///
/// # Safety
///
/// `detail` is null, or aligned and valid for a write of one struct. `len` must be aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_cheb_minimax_work_len(
    degree: usize,
    len: *mut usize,
    detail: *mut RmChebErrorDetail,
) -> i32 {
    let result = run(&["degree", "len"], || {
        if len.is_null() {
            return Err(Failure::Null("len"));
        }
        let n = ricemath_cheb::remez::minimax_work_len(degree)?;
        // SAFETY: `len` is nonnull and the caller guarantees storage for one usize.
        unsafe { len.write(n) };
        Ok(())
    });
    finish(result, detail)
}
macro_rules! minimax_out {
    ($res:ident, $m:ident) => {
        $res {
            levelled_error: $m.levelled_error,
            max_error: $m.max_error,
            iterations: $m.iterations,
            status: match $m.status {
                ricemath_cheb::remez::MinimaxStatus::Converged => 0,
                _ => 1,
            },
        }
    };
}
macro_rules! minimax_export {
    ($name:ident, $wname:ident, $t:ty, $res:ident) => {
        /// Calls `remez::minimax` with the closure `|t| f(t, ctx)`.
        ///
        /// `coeffs.len` is the degree plus 1; `work.len` is at least the value of `rm_cheb_minimax_work_len`.
        /// A null `f` or `result` returns [`RM_CHEB_NULL_POINTER`]. `*result` is written only when the status is 0.
        ///
        /// # Safety
        ///
        /// `detail` is null, or aligned and valid for a write of one struct. `f` must be safe to call with `ctx`
        /// and must not unwind. `coeffs` and `work` must be writable, and must not overlap. `result` must be aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            f: RmChebFn<$t>,
            ctx: *mut c_void,
            interval: RmChebInterval<$t>,
            tol: $t,
            max_iter: usize,
            coeffs: RmChebSliceMut<$t>,
            work: RmChebSliceMut<$t>,
            result: *mut $res,
            detail: *mut RmChebErrorDetail,
        ) -> i32 {
            let r = run(
                &[
                    "f", "ctx", "interval", "tol", "max_iter", "coeffs", "work", "result",
                ],
                || {
                    let f = require_fn(f)?;
                    if result.is_null() {
                        return Err(Failure::Null("result"));
                    }
                    let closure = c_closure(f, ctx);
                    // SAFETY: the C caller guarantees writable slices that do not overlap.
                    let m = unsafe {
                        apply_fn(interval, coeffs, work, closure, |g, iv, c, w| {
                            let o = ricemath_cheb::remez::MinimaxOptions { tol, max_iter };
                            ricemath_cheb::remez::minimax(
                                g,
                                iv.a(),
                                iv.b(),
                                c.len().saturating_sub(1),
                                o,
                                c,
                                w,
                            )
                        })?
                    };
                    // SAFETY: `result` is nonnull and the caller guarantees storage for one struct.
                    unsafe { result.write(minimax_out!($res, m)) };
                    Ok(())
                },
            );
            finish(r, detail)
        }
        /// Calls `remez::minimax_weighted` with `|t| f(t, fctx)` and the weight `|t| w(t, wctx)`.
        ///
        /// The weight must be finite and greater than 0. Other rules are those of the unweighted export.
        ///
        /// # Safety
        ///
        /// As for the unweighted export. `w` must be safe to call with `wctx` and must not unwind.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $wname(
            f: RmChebFn<$t>,
            fctx: *mut c_void,
            w: RmChebFn<$t>,
            wctx: *mut c_void,
            interval: RmChebInterval<$t>,
            tol: $t,
            max_iter: usize,
            coeffs: RmChebSliceMut<$t>,
            work: RmChebSliceMut<$t>,
            result: *mut $res,
            detail: *mut RmChebErrorDetail,
        ) -> i32 {
            let r = run(
                &[
                    "f", "fctx", "w", "wctx", "interval", "tol", "max_iter", "coeffs", "work",
                    "result",
                ],
                || {
                    let f = require_fn(f)?;
                    let w = w.ok_or(Failure::Null("w"))?;
                    if result.is_null() {
                        return Err(Failure::Null("result"));
                    }
                    let closure = c_closure(f, fctx);
                    let weight = c_closure(w, wctx);
                    // SAFETY: the C caller guarantees writable slices that do not overlap.
                    let m = unsafe {
                        apply_fn(interval, coeffs, work, closure, |g, iv, c, wk| {
                            let o = ricemath_cheb::remez::MinimaxOptions { tol, max_iter };
                            ricemath_cheb::remez::minimax_weighted(
                                g,
                                weight,
                                iv,
                                c.len().saturating_sub(1),
                                o,
                                c,
                                wk,
                            )
                        })?
                    };
                    // SAFETY: `result` is nonnull and the caller guarantees storage for one struct.
                    unsafe { result.write(minimax_out!($res, m)) };
                    Ok(())
                },
            );
            finish(r, detail)
        }
    };
}
minimax_export!(
    rm_cheb_minimax,
    rm_cheb_minimax_weighted,
    f64,
    RmChebMinimax
);
minimax_export!(
    rm_cheb_minimax_f32,
    rm_cheb_minimax_weighted_f32,
    f32,
    RmChebMinimaxF32
);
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

    fn check_byte_length_bound<T: Float>(value: T) {
        let ptr = ptr::from_ref(&value);
        let max_len = isize::MAX as usize / size_of::<T>();
        // check only inspects the pointer and length. It does not form a slice.
        // Given a nonnull pointer, lengths up to the byte bound must pass.
        assert!(check(ptr, max_len - 1, "coeffs").is_ok());
        assert!(check(ptr, max_len, "coeffs").is_ok());
        // Given the exact bound, the boundary must also clear all error detail fields.
        let result = run(&["coeffs"], || check(ptr, max_len, "coeffs"));
        assert!(result.is_ok());
        let mut detail = dirty_detail();
        assert_eq!(finish(result, &raw mut detail), 0);
        assert_eq!(detail, zero_detail());
        // When the length exceeds the bound, the helper must report the field and reason.
        assert!(matches!(
            check(ptr, max_len + 1, "coeffs"),
            Err(Failure::Core(Error::InvalidInput {
                name: "coeffs",
                reason: "is too long",
            }))
        ));
        // Null is valid only for an empty slice, including at the byte bound.
        assert!(check::<T>(ptr::null(), 0, "coeffs").is_ok());
        assert!(matches!(
            check::<T>(ptr::null(), max_len, "coeffs"),
            Err(Failure::Null("coeffs"))
        ));
    }

    #[test]
    fn check_byte_length_bound_f64() {
        check_byte_length_bound(0.0_f64);
    }

    #[test]
    fn check_byte_length_bound_f32() {
        check_byte_length_bound(0.0_f32);
    }

    #[test]
    fn error_detail_layout() {
        assert_eq!(size_of::<RmChebErrorDetail>(), 208);
        assert_eq!(offset_of!(RmChebErrorDetail, code), 0);
        assert_eq!(offset_of!(RmChebErrorDetail, set), 4);
        assert_eq!(offset_of!(RmChebErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmChebErrorDetail, found), 16);
        assert_eq!(offset_of!(RmChebErrorDetail, index), 24);
        assert_eq!(offset_of!(RmChebErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmChebErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmChebErrorDetail, field), 48);
        assert_eq!(offset_of!(RmChebErrorDetail, reason), 80);
    }

    fn detail_text<const N: usize>(text: &[c_char; N], expected: &str) {
        let bytes = text.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        assert_eq!(
            core::str::from_utf8(&bytes).map(|s| s.trim_end_matches('\0')),
            Ok(expected)
        );
        assert!(bytes.iter().skip(expected.len()).all(|&b| b == 0));
        assert_eq!(bytes.last(), Some(&0));
    }

    fn check_detail(
        error: Error,
        inputs: &[&str],
        code: i32,
        field: &str,
        reason: &str,
        numbers: Option<(u64, u64)>,
    ) {
        let fault = fault_of(&error, inputs);
        assert_eq!(
            (fault.code, fault.field, fault.reason),
            (code, field, reason)
        );
        assert_eq!(
            (fault.expected, fault.found),
            (numbers.map(|n| n.0), numbers.map(|n| n.1))
        );
        let detail = fault.detail();
        assert_eq!(detail.code, code);
        assert_eq!(detail.set, if numbers.is_some() { 3 } else { 0 });
        assert_eq!((detail.expected, detail.found), numbers.unwrap_or((0, 0)));
        assert_eq!(detail.index, 0);
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        detail_text(&detail.field, field);
        detail_text(&detail.reason, reason);
        assert_eq!(detail, fault.detail());
    }

    #[test]
    fn core_error_details() {
        check_detail(
            Error::InvalidInput {
                name: "b",
                reason: "must be greater than a",
            },
            &["interval", "coeffs", "t", "out"],
            257,
            "b",
            "must be greater than a",
            None,
        );
        check_detail(
            Error::LengthMismatch {
                name: "coeffs",
                expected: 4,
                found: 3,
            },
            &["values", "coeffs"],
            515,
            "coeffs",
            "",
            Some((4, 3)),
        );
        check_detail(
            Error::TooLarge {
                name: "out",
                value: 4098,
                max: 4097,
            },
            &["out"],
            258,
            "out",
            "",
            Some((4097, 4098)),
        );
        check_detail(
            Error::SliceTooShort {
                name: "work",
                needed: 8,
                found: 0,
            },
            &["interval", "coeffs", "out", "work", "count"],
            1028,
            "work",
            "",
            Some((8, 0)),
        );
    }

    #[test]
    fn core_text_error_details() {
        check_detail(
            Error::EmptySlice { name: "coeffs" },
            &["coeffs", "x", "out"],
            261,
            "coeffs",
            "",
            None,
        );
        check_detail(
            Error::NoConvergence {
                reason: "Francis QR",
            },
            &["h", "n", "re", "im"],
            6,
            "",
            "Francis QR",
            None,
        );
        check_detail(
            Error::InvalidInput {
                name: "f",
                reason: "must be finite",
            },
            &["f", "ctx", "interval", "coeffs", "work"],
            257,
            "f",
            "must be finite",
            None,
        );
        assert_eq!(
            (
                RM_CHEB_DETAIL_EXPECTED,
                RM_CHEB_DETAIL_FOUND,
                RM_CHEB_DETAIL_INDEX,
                RM_CHEB_DETAIL_EXPECTED_VALUE,
                RM_CHEB_DETAIL_FOUND_VALUE
            ),
            (1, 2, 4, 8, 16)
        );
    }

    #[test]
    fn detail_text_boundaries() {
        for (field, expected) in [
            (
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
            (
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
            (
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
            (
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
        ] {
            let reason = concat!(
                "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
                "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr"
            );
            let detail = fault_of(
                &Error::InvalidInput {
                    name: field,
                    reason,
                },
                &[],
            )
            .detail();
            detail_text(&detail.field, expected);
            detail_text(
                &detail.reason,
                "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
            );
            assert_eq!(detail.code, 1);
            assert_eq!(detail.set, 0);
        }
    }
    macro_rules! array {
        ($name:ident, $ty:ident, $method:ident, $($mut:tt)?) => {
            fn $name<T>(v: & $($mut)? [T]) -> $ty<T> { $ty { ptr: v.$method(), len: v.len() } }
        };
    }
    array!(input, RmChebSlice, as_ptr,);
    array!(output, RmChebSliceMut, as_mut_ptr, mut);
    macro_rules! call {
        ($call:expr) => {{
            // SAFETY: test arrays are live, aligned, and disjoint. Scalar outputs are writable.
            // Invalid pointers are used only on paths that reject them before access.
            unsafe { $call }
        }};
    }
    macro_rules! added_cases {
        ($(($test:ident, $t:ty, $bd:ident, $bf:ident, $ext:ident, $quot:ident, $comp:ident)),+ $(,)?) => {$(
            mod $test {
                use super::*;
                #[test]
                fn derivative_bits_and_errors() {
                    type BaryC = unsafe extern "C" fn( RmChebSlice<$t>, $t, *mut $t, *mut RmChebErrorDetail, ) -> i32;
                    type BaryCore = fn(&[$t], $t) -> Core<$t>;
                    let mut detail = dirty_detail();
                    let derivatives: [(BaryC, BaryCore, bool); 2] = [ ( $bd, ricemath_cheb::barycentric::barycentric_derivative::<$t>, false, ), ( $bf, ricemath_cheb::barycentric::barycentric_derivative_first::<$t>, true, ), ];
                    for (c, r, first) in derivatives { let mut nodes: [$t; 3] = [0.0; 3];
                        if !first { ricemath_cheb::chebyshev_points_second(&mut nodes).unwrap();
                        } else { ricemath_cheb::chebyshev_points_first(&mut nodes).unwrap();
                        }
                        let values = nodes.map(|x| x * x);
                        for x in nodes.into_iter().chain([0.234_375]) { let mut out: $t = 99.0;
                            assert_eq!( call!(c(input(&values), x, &raw mut out, &raw mut detail)), 0 );
                            assert_eq!(out.to_bits(), r(&values, x).unwrap().to_bits());
                            assert_eq!(detail, zero_detail());
                        }
                        let mut out: $t = 99.0;
                        assert_eq!( call!(c(input(&[]), 0.0, &raw mut out, &raw mut detail)), 261 );
                        assert_eq!(detail.code, 261);
                        detail_text(&detail.field, "values");
                        assert_eq!(out, 99.0);
                        assert_eq!( call!(c(input(&values), 0.0, ptr::null_mut(), &raw mut detail)), 775 );
                        detail_text(&detail.field, "out");
                    }
                }
                #[test]
                fn extrema_bits_and_errors() {
                    let mut detail = dirty_detail();
                    let iv = RmChebInterval { a: -1.0, b: 1.0 };
                    let coeffs: [$t; 3] = [0.0, 0.0, 1.0];
                    let mut out: [$t; 4] = [99.0; 4];
                    let mut work: [$t; 32] = [0.0; 32];
                    let expected = ricemath_cheb::roots::series_extrema(Interval::unit(), &coeffs, &mut work) .unwrap();
                    assert_eq!( call!($ext( iv, input(&coeffs), output(&mut out), output(&mut work), &raw mut detail )), 0 );
                    assert_eq!(out.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                    out.fill(99.0);
                    assert_eq!( call!($ext( iv, input(&coeffs), output(&mut out), output(&mut []), &raw mut detail )), 1028 );
                    assert_eq!(detail.code, 1028);
                    detail_text(&detail.field, "work");
                    assert_eq!(out, [99.0; 4]);
                    assert_eq!( call!($ext( iv, input(&coeffs), RmChebSliceMut { ptr: ptr::null_mut(), len: 4 }, output(&mut work), &raw mut detail )), 775 );
                    detail_text(&detail.field, "out");
                    let mut short: [$t; 3] = [99.0; 3];
                    assert_eq!( call!($ext( iv, input(&coeffs), output(&mut short), output(&mut work), &raw mut detail )), 771 );
                    assert_eq!(short, [99.0; 3]);
                    detail_text(&detail.field, "out");

                }
                #[test]
                fn construct_errors() {
                    let mut detail = dirty_detail();
                    let mut work: [$t; 32] = [0.0; 32];
                    let mut scalar: [$t; 1] = [99.0];
                    assert_eq!( call!($quot( input(&[1.0]), input(&[0.0]), output(&mut scalar), output(&mut work), &raw mut detail )), 513 );
                    detail_text(&detail.field, "b");
                    assert_eq!(scalar, [99.0]);
                    assert_eq!( call!($comp( input(&[1.0]), input(&[2.0]), output(&mut scalar), output(&mut work), &raw mut detail )), 513 );
                    detail_text(&detail.field, "g");
                    assert_eq!(scalar, [99.0]);
                    let bad_inputs: [(&[$t], &[$t], i32, &str); 2] = [(&[], &[0.0], 261, "a"), (&[1.0], &[], 517, "b")];
                    for (a, b, code, field) in bad_inputs { assert_eq!( call!($comp( input(a), input(b), output(&mut scalar), output(&mut work), &raw mut detail )), code );
                        detail_text(&detail.field, field);
                        assert_eq!(scalar, [99.0]);
                    }
                }
                #[test]
                fn construct_bits_and_pointers() {
                    type ConstructC = unsafe extern "C" fn( RmChebSlice<$t>, RmChebSlice<$t>, RmChebSliceMut<$t>, RmChebSliceMut<$t>, *mut RmChebErrorDetail, ) -> i32;
                    let mut detail = dirty_detail();
                    let mut work: [$t; 32] = [0.0; 32];
                    let constructors: [(ConstructC, ConstructRoutine<$t>, [$t; 2], [$t; 2]); 2] = [ ( $quot, ricemath_cheb::construct::series_quotient::<$t>, [0.0, 1.0], [2.0, 0.0], ), ( $comp, ricemath_cheb::construct::series_compose::<$t>, [0.0, 1.0], [0.0, 1.0], ), ];
                    for (c, r, a, b) in constructors { let mut expected: [$t; 2] = [0.0; 2];
                        let mut out: [$t; 2] = [99.0; 2];
                        r(&a, &b, &mut expected, &mut work).unwrap();
                        assert_eq!( call!(c( input(&a), input(&b), output(&mut out), output(&mut work), &raw mut detail )), 0 );
                        assert_eq!(out.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                        assert_eq!(detail, zero_detail());
                        out.fill(99.0);
                        assert_eq!( call!(c( input(&a), input(&b), output(&mut out), output(&mut []), &raw mut detail )), 1028 );
                        assert_eq!(detail.code, 1028);
                        detail_text(&detail.field, "work");
                        assert_eq!(out, [99.0; 2]);
                        assert_eq!( call!(c( input(&a), input(&b), RmChebSliceMut { ptr: ptr::null_mut(), len: 2 }, output(&mut work), &raw mut detail )), 775 );
                        detail_text(&detail.field, "coeffs");
                    }
                }
            }
        )+};
    }
    added_cases!(
        (
            added_f64,
            f64,
            rm_cheb_barycentric_derivative,
            rm_cheb_barycentric_derivative_first,
            rm_cheb_series_extrema,
            rm_cheb_series_quotient,
            rm_cheb_series_compose
        ),
        (
            added_f32,
            f32,
            rm_cheb_barycentric_derivative_f32,
            rm_cheb_barycentric_derivative_first_f32,
            rm_cheb_series_extrema_f32,
            rm_cheb_series_quotient_f32,
            rm_cheb_series_compose_f32
        ),
    );
    fn dirty_detail() -> RmChebErrorDetail {
        RmChebErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: u64::MAX,
            found: u64::MAX,
            index: u64::MAX,
            expected_value: 19.0,
            found_value: 19.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn zero_detail() -> RmChebErrorDetail {
        Fault {
            code: 0,
            field: "",
            reason: "",
            expected: None,
            found: None,
        }
        .detail()
    }
    fn assert_call_detail(detail: &RmChebErrorDetail, case: usize) {
        let (code, field, reason) = [
            (257, "b", "must be greater than a"),
            (515, "coeffs", ""),
            (1287, "count", "the pointer is null"),
            (257, "f", "must be finite"),
        ][case];
        assert_eq!(detail.code, code);
        assert_eq!(detail.set, if case == 1 { 3 } else { 0 });
        assert_eq!(
            (detail.expected, detail.found),
            if case == 1 { (4, 3) } else { (0, 0) }
        );
        assert_eq!(detail.index, 0);
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        detail_text(&detail.field, field);
        detail_text(&detail.reason, reason);
    }
    macro_rules! detail_cases {
        ($module:ident, $t:ty, $on:ident, $transform:ident, $roots:ident, $from:ident, $eval:ident) => {
            mod $module {
                use super::*;
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t {
                    <$t>::NAN
                }
                fn failed(case: usize, detail: *mut RmChebErrorDetail) -> i32 {
                    let c: [$t; 4] = [1.0; 4];
                    let mut out = [19.0; 3];
                    let mut work = [19.0; 3];
                    let mut value: $t = 99.0;
                    let iv = RmChebInterval { a: -1.0, b: 1.0 };
                    let code = match case {
                        0 => call!($on(
                            RmChebInterval { a: 2.0, b: 1.0 },
                            input(&c),
                            0.0,
                            &raw mut value,
                            detail
                        )),
                        1 => call!($transform(input(&c), output(&mut out), detail)),
                        2 => call!($roots(
                            iv,
                            input(&c),
                            output(&mut out),
                            output(&mut work),
                            ptr::null_mut(),
                            detail
                        )),
                        _ => call!($from(
                            Some(nan),
                            ptr::null_mut(),
                            iv,
                            output(&mut out),
                            output(&mut work),
                            detail
                        )),
                    };
                    assert_eq!(value, 99.0);
                    code
                }
                #[test]
                fn errors_and_clear() {
                    for case in 0..4 {
                        let mut detail = dirty_detail();
                        assert_eq!(failed(case, &raw mut detail), failed(case, ptr::null_mut()));
                        assert_call_detail(&detail, case);
                        let mut value: $t = 99.0;
                        assert_eq!(
                            call!($eval(input(&[1.0]), 0.0, &raw mut value, &raw mut detail)),
                            0
                        );
                        assert_eq!(value, 1.0);
                        assert_eq!(detail, zero_detail());
                    }
                }
                struct Nested {
                    inner: RmChebErrorDetail,
                    outer: *mut RmChebErrorDetail,
                }
                unsafe extern "C" fn nested(_: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: the test passes exclusive live Nested storage.
                    let ctx = unsafe { &mut *ctx.cast::<Nested>() };
                    let mut value: $t = 99.0;
                    assert_eq!(
                        call!($eval(input(&[]), 0.0, &raw mut value, &raw mut ctx.inner)),
                        261
                    );
                    assert_eq!(value, 99.0);
                    // SAFETY: the outer detail is live and is not written until the outer call ends.
                    assert_eq!(unsafe { ctx.outer.read() }, dirty_detail());
                    1.0
                }
                #[test]
                fn nested_details() {
                    let mut outer = dirty_detail();
                    let mut ctx = Nested {
                        inner: dirty_detail(),
                        outer: &raw mut outer,
                    };
                    let mut out: [$t; 3] = [19.0; 3];
                    let mut work = out;
                    assert_eq!(
                        call!($from(
                            Some(nested),
                            (&raw mut ctx).cast(),
                            RmChebInterval { a: -1.0, b: 1.0 },
                            output(&mut out),
                            output(&mut work),
                            &raw mut outer
                        )),
                        0
                    );
                    assert_eq!(ctx.inner.code, 261);
                    detail_text(&ctx.inner.field, "coeffs");
                    assert_eq!(outer, zero_detail());
                }
                #[test]
                fn thread_details() {
                    std::thread::scope(|scope| {
                        let handles: Vec<_> = (0..4)
                            .map(|case| {
                                scope.spawn(move || {
                                    let mut detail = dirty_detail();
                                    assert_eq!(
                                        failed(case, &raw mut detail),
                                        [257, 515, 1287, 257][case]
                                    );
                                    detail
                                })
                            })
                            .collect();
                        for (case, handle) in handles.into_iter().enumerate() {
                            assert_call_detail(&handle.join().unwrap(), case);
                        }
                    });
                }
            }
        };
    }
    detail_cases!(
        details_f64,
        f64,
        rm_cheb_eval_series_on,
        rm_cheb_values_to_coeffs,
        rm_cheb_roots,
        rm_cheb_from_fn,
        rm_cheb_eval_series
    );
    detail_cases!(
        details_f32,
        f32,
        rm_cheb_eval_series_on_f32,
        rm_cheb_values_to_coeffs_f32,
        rm_cheb_roots_f32,
        rm_cheb_from_fn_f32,
        rm_cheb_eval_series_f32
    );
    #[test]
    fn panic_detail() {
        let mut detail = dirty_detail();
        assert_eq!(
            finish(run(&[], || panic!("boundary test")), &raw mut detail),
            8
        );
        assert_eq!(detail.code, 8);
        detail_text(&detail.field, "");
        detail_text(&detail.reason, "the library had an internal error");
    }
    macro_rules! cases {
        ($test:ident, $t:ty, $first:ident, $second:ident, $eval:ident, $on:ident, $( $c:ident => $r:ident ),+) => {
            #[test]
            fn $test() {
                let mut a: [$t; 5] = [0.0; 5]; let mut b = a;
                {
                    let pairs: [(unsafe extern "C" fn(RmChebSliceMut<$t>, *mut RmChebErrorDetail) -> i32, fn(&mut [$t]) -> Core); 2] = [($first, ricemath_cheb::chebyshev_points_first::<$t>), ($second, ricemath_cheb::chebyshev_points_second::<$t>)];
                    for (c, r) in pairs {
                        assert_eq!(call!(c(output(&mut a), ptr::null_mut())), 0); r(&mut b).unwrap();
                        assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits));
                    }
                    let coeffs: [$t; 3] = [0.5, -0.25, 0.125]; let mut y: $t = 99.0;
                    assert_eq!(call!($eval(input(&coeffs), 0.3, &raw mut y, ptr::null_mut())), 0);
                    assert_eq!(y.to_bits(), ricemath_cheb::eval_series(&coeffs, 0.3).unwrap().to_bits());
                    let iv = RmChebInterval { a: 0.0, b: 2.0 };
                    assert_eq!(call!($on(iv, input(&coeffs), 1.5, &raw mut y, ptr::null_mut())), 0);
                    assert_eq!(y.to_bits(), ricemath_cheb::eval_series_on(ricemath_cheb::Interval::new(0.0, 2.0).unwrap(), &coeffs, 1.5).unwrap().to_bits());
                    $(let values: [$t; 4] = [1.0, 2.0, 4.0, 3.0]; let mut a: [$t; 4] = [0.0; 4]; let mut b = a;
                    assert_eq!(call!($c(input(&values), output(&mut a), ptr::null_mut())), 0); ricemath_cheb::$r(&values, &mut b).unwrap();
                    assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits));
                    assert_eq!(call!($c(input(&values), output(&mut a[..3]), ptr::null_mut())), 515);)+
                    for (len, status) in [(0, 261), (3, 263)] {
                        y = 99.0; assert_eq!(call!($eval(RmChebSlice { ptr: ptr::null(), len }, 0.3, &raw mut y, ptr::null_mut())), status);
                        assert_eq!(y, 99.0);
                    }
                    assert_eq!(call!($eval(RmChebSlice { ptr: coeffs.as_ptr(), len: usize::MAX }, 0.3, &raw mut y, ptr::null_mut())), 257);
                      assert_eq!(y, 99.0);
                    assert_eq!(call!($on(RmChebInterval { a: 2.0, b: 1.0 }, input(&coeffs), 1.5, &raw mut y, ptr::null_mut())), 257);
                     assert_eq!(y, 99.0);
                    assert_eq!(call!($on(iv, RmChebSlice { ptr: ptr::null(), len: 1 }, 1.0, ptr::null_mut(), ptr::null_mut())), 1031);

                    assert_eq!(call!($eval(input(&coeffs), 0.3, ptr::null_mut(), ptr::null_mut())), 775);
                    let mut large = vec![0.0; 4098]; assert_eq!(call!($first(output(&mut large), ptr::null_mut())), 258);

                    assert_eq!(finish(run(&[], || panic!("boundary test")), ptr::null_mut()), 8);

                    assert_eq!(call!($eval(input(&coeffs), 0.3, &raw mut y, ptr::null_mut())), 0);
                }
            }
        };
    }
    cases!(double, f64, rm_cheb_chebyshev_points_first, rm_cheb_chebyshev_points_second, rm_cheb_eval_series, rm_cheb_eval_series_on, rm_cheb_values_to_coeffs => values_to_coeffs, rm_cheb_coeffs_to_values => coeffs_to_values, rm_cheb_values_first_to_coeffs => values_first_to_coeffs, rm_cheb_coeffs_to_values_first => coeffs_to_values_first);
    cases!(single, f32, rm_cheb_chebyshev_points_first_f32, rm_cheb_chebyshev_points_second_f32, rm_cheb_eval_series_f32, rm_cheb_eval_series_on_f32, rm_cheb_values_to_coeffs_f32 => values_to_coeffs, rm_cheb_coeffs_to_values_f32 => coeffs_to_values, rm_cheb_values_first_to_coeffs_f32 => values_first_to_coeffs, rm_cheb_coeffs_to_values_first_f32 => coeffs_to_values_first);
    // Given invalid inputs, check the kind and argument position.
    macro_rules! error {
        ($call:expr, $core:expr, $status:expr, $position:expr) => {
            assert_eq!($call, $status + 256 * ($position + 1));
            assert_eq!(error_status(&$core.unwrap_err()), $status);
        };
    }
    // Given valid inputs, each C call must match all core output bits in both types.
    macro_rules! extended_cases {
        ($module:ident, $t:ty, $w1:ident, $w2:ident, $ev:ident, $ef:ident,
         $der:ident, $int:ident, $def:ident, $add:ident, $mul:ident, $eig:ident, $roots:ident) => {
            mod $module {
                use super::*;
                use ricemath_cheb as cheb;
                type Calc = unsafe extern "C" fn(
                    RmChebInterval<$t>,
                    RmChebSlice<$t>,
                    RmChebSliceMut<$t>, *mut RmChebErrorDetail,
                ) -> i32;
                type Alg = unsafe extern "C" fn(
                    RmChebSlice<$t>,
                    RmChebSlice<$t>,
                    RmChebSliceMut<$t>, *mut RmChebErrorDetail,
                ) -> i32;
                fn bits(a: &[$t], b: &[$t]) {
                    assert_eq!(a.len(), b.len());
                    for (a, b) in a.iter().zip(b) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                }
                fn wide() -> RmChebInterval<$t> {
                    RmChebInterval {
                        a: <$t>::from(0.0f32),
                        b: 4.0,
                    }
                }
                fn unit_interval() -> RmChebInterval<$t> {
                    RmChebInterval {
                        a: <$t>::from(-1.0f32),
                        b: 1.0,
                    }
                }
                fn series() -> [$t; 3] {
                    [<$t>::from(1.0f32), 4.0, 0.5]
                }
                #[test]
                fn weights_evals_calculus() {
                    let (iv, c) = (wide(), series());
                    let ci = Interval::new(iv.a, iv.b).unwrap();
                    let mut a = [<$t>::from(19.0f32); 5];
                    let mut b = a;
                    // SAFETY: all slices are valid and disjoint; scalar outputs are writable.
                    unsafe {
                        let weights: [(
                            unsafe extern "C" fn(RmChebSliceMut<$t>, *mut RmChebErrorDetail) -> i32,
                            fn(&mut [$t]) -> _,
                        ); 2] = [
                            ($w1, cheb::barycentric_weights_first::<$t>),
                            ($w2, cheb::barycentric_weights_second::<$t>),
                        ];
                        for (export, reference) in weights {
                            assert_eq!(export(output(&mut a), ptr::null_mut()), 0);
                            reference(&mut b).unwrap();
                            bits(&a, &b);
                        }
                        let values = [<$t>::from(2.0f32), 5.0, 7.0];
                        let mut value = <$t>::from(19.0f32);
                        let evals: [(
                            unsafe extern "C" fn(RmChebSlice<$t>, $t, *mut $t, *mut RmChebErrorDetail) -> i32,
                            fn(&[$t], $t) -> _,
                        ); 2] = [
                            ($ev, cheb::barycentric_eval::<$t>),
                            ($ef, cheb::barycentric_eval_first::<$t>),
                        ];
                        for (export, reference) in evals {
                            assert_eq!(export(input(&values), 0.25, &mut value, ptr::null_mut()), 0);
                            bits(&[value], &[reference(&values, 0.25).unwrap()]);
                        }
                        let calculus: [(Calc, fn(Interval<$t>, &[$t], &mut [$t]) -> _, usize); 2] =
                            [($der, cheb::derivative::<$t>, 3), ($int, cheb::integral::<$t>, 4)];
                        for (export, reference, n) in calculus {
                            assert_eq!(export(iv, input(&c), output(&mut a[..n]), ptr::null_mut()), 0);
                            reference(ci, &c, &mut b[..n]).unwrap();
                            bits(&a[..n], &b[..n]);
                        }
                        assert_eq!($def(iv, input(&c), &mut value, ptr::null_mut()), 0);
                        bits(&[value], &[cheb::definite_integral(ci, &c).unwrap()]);
                    }
                }
                #[test]
                fn algebra_eigenvalues_roots() {
                    let unit = unit_interval();
                    let mut a = [<$t>::from(19.0f32); 5];
                    let mut b = a;
                    // SAFETY: all slices are valid and disjoint; scalar outputs are writable.
                    unsafe {
                        let algebra: [(Alg, fn(&[$t], &[$t], &mut [$t]) -> _, &[$t], usize); 2] = [
                            ($add, cheb::series_add::<$t>, &[3.0], 2),
                            ($mul, cheb::series_multiply::<$t>, &[3.0, 0.5], 3),
                        ];
                        for (export, reference, rhs, n) in algebra {
                            let lhs = [<$t>::from(1.0f32), 2.0];
                            assert_eq!(export(input(&lhs), input(rhs), output(&mut a[..n]), ptr::null_mut()), 0);
                            reference(&lhs, rhs, &mut b[..n]).unwrap();
                            bits(&a[..n], &b[..n]);
                        }
                        let mut h = [<$t>::from(0.0f32), -1.0, 1.0, 0.0];
                        let mut hc = h;
                        let mut re = [<$t>::from(19.0f32); 2];
                        let mut im = re;
                        let mut rc = re;
                        let mut ic = re;
                        assert_eq!($eig(output(&mut h), 2, output(&mut re), output(&mut im), ptr::null_mut()), 0);
                        cheb::hessenberg_eigenvalues(&mut hc, 2, &mut rc, &mut ic).unwrap();
                        bits(&h, &hc);
                        bits(&re, &rc);
                        bits(&im, &ic);
                        assert_eq!(re, [0.0, 0.0]);
                        assert_eq!(im, [-1.0, 1.0]);
                        let mut work = [<$t>::from(19.0f32); 8];
                        let mut wc = work;
                        let mut count = 19;
                        let root_cases: [(&[$t], usize); 2] =
                            [(&[0.25, 1.0], 1), (&[0.0, 0.0, 1.0], 2)];
                        for (coeffs, expected) in root_cases {
                            let out = output(&mut a);
                            assert_eq!(
                                $roots(unit, input(coeffs), out, output(&mut work), &mut count, ptr::null_mut()),
                                0
                            );
                            let n = cheb::roots(Interval::unit(), coeffs, &mut b, &mut wc).unwrap();
                            assert_eq!(count, expected);
                            assert_eq!(count, n);
                            bits(&a[..n], &b[..n]);
                            bits(&work, &wc);
                        }
                    }
                }
                #[test]
                fn root_errors() {
                    let (iv, unit) = (wide(), unit_interval());
                    let mut a = [<$t>::from(19.0f32); 5];
                    let mut b = a;
                    let mut work = [<$t>::from(19.0f32); 8];
                    let mut wc = work;
                    let mut count = 19;
                    let t2 = [<$t>::from(0.0f32), 0.0, 1.0];
                    let zero = [<$t>::from(0.0f32); 2];
                    // SAFETY: all slices are valid and disjoint; scalar outputs are writable.
                    unsafe {
                        error!(
                            $roots(
                                unit,
                                input(&t2),
                                output(&mut a),
                                output(&mut work[..1]),
                                &mut count, ptr::null_mut()
                            ),
                            cheb::roots(Interval::unit(), &t2, &mut b, &mut wc[..1]),
                            4,
                            3
                        );

                        assert_eq!(count, 19);
                        error!(
                            $roots(
                                unit,
                                input(&zero),
                                output(&mut a),
                                output(&mut work),
                                &mut count, ptr::null_mut()
                            ),
                            cheb::roots(Interval::unit(), &zero, &mut b, &mut wc),
                            1,
                            1
                        );
                        let before = a;
                        let wb = work;
                        assert_eq!(
                            $roots(
                                unit,
                                input(&t2),
                                output(&mut a),
                                output(&mut work),
                                ptr::null_mut(), ptr::null_mut()
                            ),
                            1287
                        );

                        bits(&a, &before);
                        bits(&work, &wb);
                        // Null count wins over an invalid input pointer and interval.
                        let bad = RmChebSlice {
                            ptr: ptr::null(),
                            len: 3,
                        };
                        assert_eq!(
                            $roots(iv, bad, output(&mut a), output(&mut work), ptr::null_mut(), ptr::null_mut()),
                            1287
                        );
                    }
                }
                #[test]
                fn series_errors() {
                    let (iv, c) = (wide(), series());
                    let ci = Interval::new(iv.a, iv.b).unwrap();
                    let mut a = [<$t>::from(19.0f32); 5];
                    let mut b = a;
                    let mut h = [<$t>::from(0.0f32), -1.0, 1.0, 0.0];
                    let mut hc = h;
                    let mut re = [<$t>::from(19.0f32); 2];
                    let mut im = re;
                    let mut rc = re;
                    let mut ic = re;
                    let values = [<$t>::from(2.0f32), 5.0, 7.0];
                    let mut value = <$t>::from(19.0f32);
                    // SAFETY: all slices are valid and disjoint; scalar outputs are writable.
                    unsafe {
                        error!(
                            $der(iv, input(&c), output(&mut a[..2]), ptr::null_mut()),
                            cheb::derivative(ci, &c, &mut b[..2]),
                            3,
                            2
                        );

                        for n in [0, 257] {
                            error!(
                                $eig(output(&mut h), n, output(&mut re), output(&mut im), ptr::null_mut()),
                                cheb::hessenberg_eigenvalues(&mut hc, n, &mut rc, &mut ic),
                                if n == 0 { 5 } else { 2 },
                                if n == 0 { 0 } else { 1 }
                            );
                        }
                        let empty = RmChebSliceMut {
                            ptr: ptr::null_mut(),
                            len: 0,
                        };
                        error!(
                            $mul(input(&c), input(&c), empty, ptr::null_mut()),
                            cheb::series_multiply(&c, &c, &mut []),
                            5,
                            2
                        );
                        error!(
                            $ev(input(&values), <$t>::NAN, &mut value, ptr::null_mut()),
                            cheb::barycentric_eval(&values, <$t>::NAN),
                            1,
                            1
                        );
                        assert_eq!(value.to_bits(), (<$t>::from(19.0f32)).to_bits());
                    }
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
    macro_rules! c_callbacks {
        ($square:ident, $bad:ident, $re:ident, $t:ty, $eval:ident) => {
            unsafe extern "C" fn $square(t: $t, ctx: *mut core::ffi::c_void) -> $t {
                // SAFETY: the tests pass a writable u32 as ctx.
                unsafe {
                    *ctx.cast::<u32>() += 1;
                }
                t * t
            }
            unsafe extern "C" fn $bad(_t: $t, _ctx: *mut core::ffi::c_void) -> $t {
                <$t>::NAN
            }
            unsafe extern "C" fn $re(t: $t, _ctx: *mut core::ffi::c_void) -> $t {
                let mut y = <$t>::from(0.0f32);
                // SAFETY: y is writable. The empty input has a null pointer and length zero.
                unsafe {
                    $eval(
                        RmChebSlice {
                            ptr: ptr::null(),
                            len: 0,
                        },
                        0.0,
                        &mut y,
                        ptr::null_mut(),
                    );
                }
                t * t
            }
        };
    }
    c_callbacks!(square_f64, nan_f64, reenter_f64, f64, rm_cheb_eval_series);
    c_callbacks!(
        square_f32,
        nan_f32,
        reenter_f32,
        f32,
        rm_cheb_eval_series_f32
    );
    macro_rules! callback_cases {
        ($test:ident, $t:ty, $from:ident, $adaptive:ident, $tol:expr, $square:ident, $bad:ident, $re:ident) => {
            mod $test {
                use super::*;
                #[test]
                fn callbacks() {
                    let mut calls = 0_u32;
                    let ctx = ptr::from_mut(&mut calls).cast::<core::ffi::c_void>();
                    let on = RmChebInterval {
                        a: <$t>::from(0.0f32),
                        b: 2.0,
                    };
                    let unit = RmChebInterval {
                        a: <$t>::from(-1.0f32),
                        b: 1.0,
                    };
                    let on_iv = ricemath_cheb::Interval::new(on.a, on.b).unwrap();
                    let unit_iv = ricemath_cheb::Interval::new(unit.a, unit.b).unwrap();
                    let bits = |a: &[$t], b: &[$t]| {
                        assert_eq!(a.len(), b.len());
                        for (a, b) in a.iter().zip(b) {
                            assert_eq!(a.to_bits(), b.to_bits());
                        }
                    };
                    // SAFETY: every slice is live, aligned, and disjoint. ctx points at calls. len is writable.
                    unsafe {
                        let mut coeffs = [<$t>::from(19.0f32); 5];
                        let mut work = [<$t>::from(19.0f32); 5];
                        let mut core_c = coeffs;
                        let mut core_w = work;
                        assert_eq!(
                            $from(
                                Some($square),
                                ctx,
                                on,
                                output(&mut coeffs),
                                output(&mut work),
                                ptr::null_mut()
                            ),
                            0
                        );
                        ricemath_cheb::from_fn(|t| t * t, on_iv, &mut core_c, &mut core_w).unwrap();
                        bits(&coeffs, &core_c);
                        assert_eq!(calls, 5);

                        calls = 0;
                        let mut coeffs = [<$t>::from(19.0f32); 33];
                        let mut work = [<$t>::from(19.0f32); 33];
                        let mut core_c = coeffs;
                        let mut core_w = work;
                        let mut len = 19_usize;
                        let mut core_calls = 0_u32;
                        assert_eq!(
                            $adaptive(
                                Some($square),
                                ctx,
                                unit,
                                $tol,
                                output(&mut coeffs),
                                output(&mut work),
                                &mut len,
                                ptr::null_mut()
                            ),
                            0
                        );
                        let n = ricemath_cheb::from_fn_adaptive(
                            |t| {
                                core_calls += 1;
                                t * t
                            },
                            unit_iv,
                            $tol,
                            &mut core_c,
                            &mut core_w,
                        )
                        .unwrap();
                        assert_eq!(len, 3);
                        assert_eq!(len, n);
                        bits(&coeffs, &core_c);
                        assert_eq!(calls, core_calls);
                    }
                    errors();
                    limits();
                }
                fn errors() {
                    let mut calls = 0_u32;
                    let ctx = ptr::from_mut(&mut calls).cast::<core::ffi::c_void>();
                    let on = RmChebInterval {
                        a: <$t>::from(0.0f32),
                        b: 2.0,
                    };
                    let unit = RmChebInterval {
                        a: <$t>::from(-1.0f32),
                        b: 1.0,
                    };
                    let mut coeffs = [<$t>::from(19.0f32); 33];
                    let mut work = coeffs;
                    let mut len;
                    // SAFETY: slices are live and disjoint. ctx and len are writable.
                    unsafe {
                        calls = 0;
                        len = 19;
                        assert_eq!(
                            $adaptive(
                                None,
                                ctx,
                                unit,
                                $tol,
                                output(&mut coeffs),
                                output(&mut work),
                                &mut len,
                                ptr::null_mut()
                            ),
                            263
                        );

                        assert_eq!(len, 19);
                        assert_eq!(calls, 0);
                        assert_eq!(
                            $adaptive(
                                None,
                                ctx,
                                unit,
                                $tol,
                                output(&mut coeffs),
                                output(&mut work),
                                ptr::null_mut(),
                                ptr::null_mut()
                            ),
                            263
                        );

                        assert_eq!(calls, 0);
                        assert_eq!(
                            $adaptive(
                                Some($square),
                                ctx,
                                unit,
                                $tol,
                                output(&mut coeffs),
                                output(&mut work),
                                ptr::null_mut(),
                                ptr::null_mut()
                            ),
                            1799
                        );

                        assert_eq!(calls, 0);
                        calls = 0;
                        assert_eq!(
                            $from(
                                None,
                                ctx,
                                on,
                                output(&mut coeffs),
                                output(&mut work),
                                ptr::null_mut()
                            ),
                            263
                        );

                        assert_eq!(calls, 0);
                    }
                    bad_callbacks();
                }
                fn bad_callbacks() {
                    let mut calls = 0_u32;
                    let ctx = ptr::from_mut(&mut calls).cast::<core::ffi::c_void>();
                    let on = RmChebInterval {
                        a: <$t>::from(0.0f32),
                        b: 2.0,
                    };
                    let unit = RmChebInterval {
                        a: <$t>::from(-1.0f32),
                        b: 1.0,
                    };
                    let bits = |a: &[$t], b: &[$t]| {
                        assert_eq!(a.len(), b.len());
                        for (a, b) in a.iter().zip(b) {
                            assert_eq!(a.to_bits(), b.to_bits());
                        }
                    };
                    let mut coeffs = [<$t>::from(19.0f32); 33];
                    let mut work = coeffs;
                    let mut len;
                    // SAFETY: slices are live and disjoint. ctx and len are writable.
                    unsafe {
                        let mut kept = [<$t>::from(19.0f32), 18.0, 17.0, 16.0, 15.0];
                        let saved = kept;
                        let mut short_w = [<$t>::from(7.0f32); 5];
                        assert_eq!(
                            $from(
                                Some($bad),
                                ctx,
                                on,
                                output(&mut kept),
                                output(&mut short_w),
                                ptr::null_mut()
                            ),
                            257
                        );

                        bits(&kept, &saved);
                        len = 19;
                        calls = 0;
                        assert_eq!(
                            $adaptive(
                                Some($bad),
                                ctx,
                                unit,
                                $tol,
                                output(&mut coeffs),
                                output(&mut work),
                                &mut len,
                                ptr::null_mut()
                            ),
                            257
                        );

                        assert_eq!(len, 19);
                        assert_eq!(calls, 0);
                    }
                }
                fn limits() {
                    let mut calls = 0_u32;
                    let ctx = ptr::from_mut(&mut calls).cast::<core::ffi::c_void>();
                    let on = RmChebInterval {
                        a: <$t>::from(0.0f32),
                        b: 2.0,
                    };
                    let unit = RmChebInterval {
                        a: <$t>::from(-1.0f32),
                        b: 1.0,
                    };
                    let mut coeffs = [<$t>::from(19.0f32); 33];
                    let mut work = coeffs;
                    let mut len;
                    // SAFETY: slices are live and disjoint. ctx and len are writable.
                    unsafe {
                        calls = 0;
                        len = 19;
                        let mut short = [<$t>::from(19.0f32); 32];
                        assert_eq!(
                            $adaptive(
                                Some($square),
                                ctx,
                                unit,
                                $tol,
                                output(&mut short),
                                output(&mut work),
                                &mut len,
                                ptr::null_mut()
                            ),
                            1284
                        );

                        assert_eq!(calls, 0);
                        assert_eq!(len, 19);
                        calls = 0;
                        assert_eq!(
                            $adaptive(
                                Some($square),
                                ctx,
                                unit,
                                0.0,
                                output(&mut coeffs),
                                output(&mut work),
                                &mut len,
                                ptr::null_mut()
                            ),
                            1025
                        );

                        assert_eq!(calls, 0);
                        assert_eq!(len, 19);
                        calls = 0;
                        let mut work17 = [<$t>::from(19.0f32); 17];
                        assert_eq!(
                            $adaptive(
                                Some($square),
                                ctx,
                                unit,
                                $tol,
                                output(&mut coeffs),
                                output(&mut work17),
                                &mut len,
                                ptr::null_mut()
                            ),
                            1540
                        );

                        assert_eq!(calls, 0);
                        assert_eq!(len, 19);

                        let mut series = [<$t>::from(19.0f32); 5];
                        let mut series_w = [<$t>::from(19.0f32); 5];
                        assert_eq!(
                            $from(
                                Some($re),
                                ctx,
                                on,
                                output(&mut series),
                                output(&mut series_w),
                                ptr::null_mut()
                            ),
                            0
                        );
                    }
                }
            }
        };
    }
    callback_cases!(
        callback_double,
        f64,
        rm_cheb_from_fn,
        rm_cheb_from_fn_adaptive,
        1e-12,
        square_f64,
        nan_f64,
        reenter_f64
    );
    callback_cases!(
        callback_single,
        f32,
        rm_cheb_from_fn_f32,
        rm_cheb_from_fn_adaptive_f32,
        1e-6_f32,
        square_f32,
        nan_f32,
        reenter_f32
    );
}

mod number_forms;
pub use number_forms::RmRatio;
mod number_forms_generated;
pub use number_forms_generated::*;
