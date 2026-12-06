//! A thin WebAssembly boundary for Chebyshev routines. One instance is for one thread.
//! A Rust panic is a trap (`WebAssembly.RuntimeError`). The module allocates its lists.
use core::{
    cell::RefCell,
    ffi::{CStr, c_char},
};
use ricemath_cheb::{Error, Float, Interval, adaptive, algebra, calculus, construct, eigen, roots};
use ricemath_cheb::{barycentric as b, clenshaw as c, points as p, transform as t};
use ricemath_cheb_capi::error_status;

/// An error record. Start with all zeros, then set status.
/// `InvalidInput` sets name and reason; `TooLarge` sets name, expected=max, found=value;
/// `LengthMismatch` sets name, expected, found; `SliceTooShort` sets name, expected=needed,
/// found; `EmptySlice` sets name; `NoConvergence` sets reason.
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
fn text<const N: usize>(out: &mut [c_char; N], s: &str) {
    for (dest, src) in out.iter_mut().take(N.saturating_sub(1)).zip(s.bytes()) {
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
        
        Error::LengthMismatch { name, expected: needed, found } | Error::SliceTooShort {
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

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_cheb_host(handle: u32, t: f64) -> f64;
}
#[cfg(not(target_arch = "wasm32"))]
type Host = fn(u32, f64) -> f64;
#[cfg(not(target_arch = "wasm32"))]
std::thread_local! {
    static HOST: core::cell::Cell<Option<Host>> = const { core::cell::Cell::new(None) };
}
/// Set the host callback for this native thread. `None` makes it return NaN.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_host_stand_in(f: Option<Host>) {
    HOST.with(|host| host.set(f));
}
fn host_call(handle: u32, t: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the host import accepts scalar values and returns a scalar value.
    unsafe {
        rm_cheb_host(handle, t)
    }
    #[cfg(not(target_arch = "wasm32"))]
    HOST.with(core::cell::Cell::get)
        .map_or(f64::NAN, |f| f(handle, t))
}
/// Names of the test functions, in index order.
pub const TEST_FUNCTION_NAMES: [&str; 9] = [
    "const3", "line", "poly5", "exp", "runge", "nearpole", "abs", "osc", "nan",
];
/// Evaluate a test function. Unknown indices return NaN.
pub fn test_function<T: Float>(index: u32, t: T) -> T {
    // Formulas and operation order come from `func` in tests/common/mod.rs.
    match index {
        0 => t * T::ZERO + T::from_f64(3.0),
        1 => T::TWO * t - T::ONE,
        2 => ((t * t - T::TWO) * t * t + T::HALF) * t,
        3 => t.exp(),
        4 => T::ONE / (T::ONE + T::from_f64(25.0) * t * t),
        5 => T::ONE / (T::from_f64(1.0625) - t),
        6 => t.abs(),
        7 => (T::from_f64(6.0) * t).sin(),
        _ => T::from_f64(f64::NAN),
    }
}
fn whole(value: f64, max: u32) -> Result<usize, Fault> {
    let bad = Fault::BadCall("integer argument is outside its range");
    if !(0.0..=f64::from(max)).contains(&value) {
        return Err(bad);
    }
    if value == 0.0 {
        return Ok(0);
    }
    // Decode a nonnegative binary64 value. A u32 has at most 32 significant bits.
    let bits = value.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7ff).map_err(|_| bad)? - 1023;
    if !(0..=31).contains(&exponent) {
        return Err(Fault::BadCall("integer argument is outside its range"));
    }
    let shift = u32::try_from(52 - exponent)
        .map_err(|_| Fault::BadCall("integer argument is outside its range"))?;
    let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    if significand & ((1_u64 << shift) - 1) != 0 {
        return Err(Fault::BadCall("integer argument is outside its range"));
    }
    usize::try_from(significand >> shift)
        .map_err(|_| Fault::BadCall("integer argument is outside its range"))
}
fn at<T: Copy>(values: &[T], index: usize) -> Result<T, Fault> {
    values.get(index).copied().ok_or(Fault::BadCall("argument list is too short"))
}
fn tail<T>(values: &[T], start: usize) -> Result<&[T], Fault> {
    values.get(start..).ok_or(Fault::BadCall("argument list is too short"))
}
// The ABI exposes the low 32 address bits on native hosts, and the full wasm32 address.
fn address<T>(pointer: *const T) -> u32 {
    let bytes = pointer.addr().to_le_bytes();
    let mut low = [0; 4];
    for (dest, src) in low.iter_mut().zip(bytes) {
        *dest = src;
    }
    u32::from_le_bytes(low)
}
fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
/// The function number is the index in this list.
pub const FUNCTION_NAMES: [&CStr; 34] = [
    c"chebyshev_points_first",
    c"chebyshev_points_second",
    c"eval_series",
    c"eval_series_on",
    c"values_to_coeffs",
    c"coeffs_to_values",
    c"values_first_to_coeffs",
    c"coeffs_to_values_first",
    c"barycentric_weights_first",
    c"barycentric_weights_second",
    c"barycentric_eval",
    c"barycentric_eval_first",
    c"derivative",
    c"integral",
    c"definite_integral",
    c"series_add",
    c"series_multiply",
    c"hessenberg_eigenvalues",
    c"roots",
    c"from_fn",
    c"from_fn_adaptive",
    c"series_multiply_x",
    c"series_from_monomial",
    c"series_to_monomial",
    c"derivative_at",
    c"derivative_n",
    c"integral_between",
    c"clenshaw_curtis_weights",
    c"fejer_weights",
    c"barycentric_derivative",
    c"barycentric_derivative_first",
    c"series_extrema",
    c"series_quotient",
    c"series_compose",
];
/// A malformed call has this status code.
pub const RM_CHEB_WASM_BAD_CALL: i32 = 100;
/// A call fault from this boundary or the core crate.
#[derive(Debug)]
pub enum Fault {
    /// The function number or argument list is invalid.
    BadCall(&'static str),
    /// The core routine rejected an input.
    Core(Error),
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
/// Call a numbered core routine. Float inputs are rounded to `T`.
/// On success, replace `out` with the result list.
///
/// # Errors
/// Returns `Fault::BadCall` for an invalid function number or argument list.
/// Returns `Fault::Core` if the core routine rejects an input.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let fixed = match function {
        0..=2 | 8..=11 | 15 | 17 | 27..=30 => 1,
        3 => 3,
        4..=7 | 21..=23 => 0,
        12..=14 | 16 | 18 => 2,
        19 => 4,
        20 => 6,
        24 | 25 => 3,
        26 => 4,
        31..=33 => 2,
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    if args.len() < fixed {
        return Err(Fault::BadCall("argument list is too short"));
    }
    let a: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let mut result = Vec::new();
    match function {
        0 | 1 | 8 | 9 => call_points(function, args, &mut result)?,
        }
        4..=7 => call_transform(function, &a, &mut result)?,
        }
        12..=14 | 18 => call_calculus_roots(function, &a, &mut result)?,
        }
        15 | 16 => call_binary_algebra(function, args, &a, &mut result)?,
        }
        21 | 22 => call_monomial_from(function, &a, &mut result)?,
        }
        23 => call_monomial_to(&a, &mut result)?,
        }
        24..=26 | 31 => call_calculus_at(function, args, &a, &mut result)?,
        }
        27 | 28 => call_weights(function, args, &mut result)?,
        }
        29 | 30 => call_barycentric_at(function, &a, &mut result)?,
        } else {
            b::barycentric_derivative_first(tail(a, 1)?, at(a, 0)?)?
        }),
        32 | 33 => call_construct_binary(function, args, &a, &mut result)?,
        }
        17 => call_eigenvalues(args, &a, &mut result)?,
        }
        19 | 20 => call_construct_fn(function, args, &a, &mut result)?,
        }
        _ => call_evaluate(function, &a, &mut result)?,
    }
    *out = result.into_iter().map(T::to_f64).collect();
    Ok(())
}
fn call_points<T: Float>(function: u32, args: &[f64], result: &mut Vec<T>) -> Result<(), Fault> {
let n = whole(at(args, 0)?, 16_777_216)
                .map_err(|_| Fault::BadCall("length must be whole and in 0..=16777216"))?;
            result.resize(n, T::ZERO);
            match function {
                0 => p::chebyshev_points_first(result),
                1 => p::chebyshev_points_second(result),
                8 => b::barycentric_weights_first(result),
                _ => b::barycentric_weights_second(result),
            }?;
    Ok(())
}

fn call_transform<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
result.resize(a.len(), T::ZERO);
            match function {
                4 => t::values_to_coeffs(&a, result),
                5 => t::coeffs_to_values(&a, result),
                6 => t::values_first_to_coeffs(&a, result),
                _ => t::coeffs_to_values_first(&a, result),
            }?;
    Ok(())
}

fn call_calculus_roots<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
let interval = Interval::new(at(a, 0)?, at(a, 1)?)?;
            let coeffs = tail(a, 2)?;
            match function {
                12 => {
                    result.resize(coeffs.len(), T::ZERO);
                    calculus::derivative(interval, coeffs, result)?;
                }
                13 => {
                    result.resize(coeffs.len() + 1, T::ZERO);
                    calculus::integral(interval, coeffs, result)?;
                }
                14 => result.push(calculus::definite_integral(interval, coeffs)?),
                _ => {
                    let dd = coeffs.len().saturating_sub(1).min(256);
                    result.resize(dd.max(1), T::ZERO);
                    let mut work = vec![T::ZERO; (dd * dd + 2 * dd).max(1)];
                    let n = roots(interval, coeffs, result, &mut work)?;
                    result.truncate(n);
                };
    Ok(())
}

fn call_binary_algebra<T: Float>(function: u32, args: &[f64], a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
let offset = if function == 15 { 1 } else { 2 };
            let na = whole(at(args, offset - 1)?, 16_777_216)?;
            let values = tail(a, offset)?;
            if na > values.len() {
                return Err(Fault::BadCall("na exceeds the list length"));
            }
            let (left, right) = values.split_at(na);
            let n = if function == 15 {
                left.len().max(right.len())
            } else {
                whole(at(args, 0)?, 16_777_216)?
            };
            result.resize(n, T::ZERO);
            if function == 15 {
                algebra::series_add(left, right, result)?;
            } else {
                algebra::series_multiply(left, right, result)?;
    Ok(())
}

fn call_monomial_from<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
result.resize(a.len() + usize::from(function == 21), T::ZERO);
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 22563 bytes)
