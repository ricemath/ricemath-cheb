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
    if !(0.0..=f64::from(max)).contains(&value) || value != f64::from(value as u32) {
        return Err(Fault::BadCall("integer argument is outside its range"));
    }
    Ok(value as usize)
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
    Core(ricemath_cheb::Error),
}
impl From<ricemath_cheb::Error> for Fault {
    fn from(e: ricemath_cheb::Error) -> Self {
        Self::Core(e)
    }
}
/// Call a numbered core routine. Float inputs are rounded to `T`.
/// On success, replace `out` with the result list.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let fixed = match function {
        0..=2 | 8..=11 => 1,
        3 => 3,
        4..=7 | 21 | 22 => 0,
        12..=14 | 16 | 18 => 2,
        15 | 17 => 1,
        19 => 4,
        20 => 6,
        23 => 0,
        24 | 25 => 3,
        26 => 4,
        27..=30 => 1,
        31..=33 => 2,
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    if args.len() < fixed {
        return Err(Fault::BadCall("argument list is too short"));
    }
    let a: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let mut result = Vec::new();
    match function {
        0 | 1 | 8 | 9 => {
            let n = args[0];
            if !(0.0..=16777216.0).contains(&n) || n != (n as usize) as f64 {
                return Err(Fault::BadCall("length must be whole and in 0..=16777216"));
            }
            result.resize(n as usize, T::ZERO);
            match function {
                0 => p::chebyshev_points_first(&mut result),
                1 => p::chebyshev_points_second(&mut result),
                8 => b::barycentric_weights_first(&mut result),
                _ => b::barycentric_weights_second(&mut result),
            }?;
        }
        4..=7 => {
            result.resize(a.len(), T::ZERO);
            match function {
                4 => t::values_to_coeffs(&a, &mut result),
                5 => t::coeffs_to_values(&a, &mut result),
                6 => t::values_first_to_coeffs(&a, &mut result),
                _ => t::coeffs_to_values_first(&a, &mut result),
            }?;
        }
        12..=14 | 18 => {
            let interval = Interval::new(a[0], a[1])?;
            let coeffs = &a[2..];
            match function {
                12 => {
                    result.resize(coeffs.len(), T::ZERO);
                    calculus::derivative(interval, coeffs, &mut result)?;
                }
                13 => {
                    result.resize(coeffs.len() + 1, T::ZERO);
                    calculus::integral(interval, coeffs, &mut result)?;
                }
                14 => result.push(calculus::definite_integral(interval, coeffs)?),
                _ => {
                    let dd = coeffs.len().saturating_sub(1).min(256);
                    result.resize(dd.max(1), T::ZERO);
                    let mut work = vec![T::ZERO; (dd * dd + 2 * dd).max(1)];
                    let n = roots(interval, coeffs, &mut result, &mut work)?;
                    result.truncate(n);
                }
            }
        }
        15 | 16 => {
            let offset = if function == 15 { 1 } else { 2 };
            let na = whole(args[offset - 1], 16777216)?;
            let values = &a[offset..];
            if na > values.len() {
                return Err(Fault::BadCall("na exceeds the list length"));
            }
            let (left, right) = values.split_at(na);
            let n = if function == 15 {
                left.len().max(right.len())
            } else {
                whole(args[0], 16777216)?
            };
            result.resize(n, T::ZERO);
            if function == 15 {
                algebra::series_add(left, right, &mut result)?;
            } else {
                algebra::series_multiply(left, right, &mut result)?;
            }
        }
        21 | 22 => {
            result.resize(a.len() + usize::from(function == 21), T::ZERO);
            if function == 21 {
                algebra::series_multiply_x(&a, &mut result)?;
            } else {
                algebra::series_from_monomial(&a, &mut result)?;
            }
        }
        23 => {
            result.resize(a.len(), T::ZERO);
            algebra::series_to_monomial(&a, &mut result, &mut vec![T::ZERO; 2 * a.len()])?;
        }
        24..=26 | 31 => {
            let interval = Interval::new(a[0], a[1])?;
            match function {
                24 => result.push(calculus::derivative_at(interval, &a[3..], a[2])?),
                25 => {
                    result.resize(a.len() - 3, T::ZERO);
                    calculus::derivative_n(
                        interval,
                        &a[3..],
                        whole(args[2], 16777216)?,
                        &mut result,
                    )?;
                }
                26 => result.push(calculus::integral_between(interval, &a[4..], a[2], a[3])?),
                _ => {
                    let n = a.len() - 2;
                    let d = n.saturating_sub(1).min(256);
                    result.extend(roots::series_extrema(
                        interval,
                        &a[2..],
                        &mut vec![T::ZERO; n + d * d + 2 * d],
                    )?);
                }
            }
        }
        27 | 28 => {
            result.resize(whole(args[0], 16777216)?, T::ZERO);
            if function == 27 {
                calculus::clenshaw_curtis_weights(&mut result)?;
            } else {
                calculus::fejer_weights(&mut result)?;
            }
        }
        29 | 30 => result.push(if function == 29 {
            b::barycentric_derivative(&a[1..], a[0])?
        } else {
            b::barycentric_derivative_first(&a[1..], a[0])?
        }),
        32 | 33 => {
            let n = whole(args[0], 16777216)?;
            let na = whole(args[1], 16777216)?;
            if na > a.len() - 2 {
                return Err(Fault::BadCall("na exceeds the list length"));
            }
            let (left, right) = a[2..].split_at(na);
            result.resize(n, T::ZERO);
            let mut work = vec![T::ZERO; 2 * n];
            if function == 32 {
                construct::series_quotient(left, right, &mut result, &mut work)?;
            } else {
          
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 19658 bytes)
