//! A thin WebAssembly boundary for Chebyshev routines. One instance is for one thread.
//! A Rust panic is a trap (`WebAssembly.RuntimeError`). The module allocates its lists.
use core::{
    cell::RefCell,
    ffi::{CStr, c_char},
};
use ricemath_cheb::{
    Error, Float, Interval, adaptive, algebra, calculus, construct, eigen, remez, roots,
};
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
        Error::LengthMismatch {
            name,
            expected: needed,
            found,
        }
        | Error::SliceTooShort {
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
    values
        .get(index)
        .copied()
        .ok_or(Fault::BadCall("argument list is too short"))
}
fn tail<T>(values: &[T], start: usize) -> Result<&[T], Fault> {
    values
        .get(start..)
        .ok_or(Fault::BadCall("argument list is too short"))
}
// The ABI exposes the low 32 address bits on native hosts, and the full wasm32 address.
fn address<T>(pointer: *const T) -> u32 {
    count(pointer.addr())
}
fn count(value: usize) -> u32 {
    let bytes = value.to_le_bytes();
    let mut low = [0; 4];
    for (dest, src) in low.iter_mut().zip(bytes) {
        *dest = src;
    }
    u32::from_le_bytes(low)
}
/// The function number is the index in this list.
pub const FUNCTION_NAMES: [&CStr; 46] = [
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
    c"values_to_coeffs_fast",
    c"values_first_to_coeffs_fast",
    c"coeffs_to_values_fast",
    c"coeffs_to_values_first_fast",
    c"values_to_coeffs_u",
    c"coeffs_to_values_u",
    c"eval_series_u",
    c"amplitude_phase",
    c"fast_work_len",
    c"minimax",
    c"minimax_weighted",
    c"minimax_work_len",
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
        0..=2 | 8..=11 | 15 | 17 | 27..=30 | 38 | 39 | 42 | 45 => 1,
        3 | 24 | 25 => 3,
        4..=7 | 21..=23 | 34..=37 => 0,
        12..=14 | 16 | 18 | 31..=33 | 40 => 2,
        19 | 26 | 41 => 4,
        20 | 43 => 6,
        44 => 7,
        _ => return Err(Fault::BadCall("unknown function number")),
    };
    if args.len() < fixed {
        return Err(Fault::BadCall("argument list is too short"));
    }
    let a: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let mut result = Vec::new();
    match function {
        0 | 1 | 8 | 9 => call_points(function, args, &mut result)?,
        4..=7 => call_transform(function, &a, &mut result)?,
        34..=37 => call_fast(function, &a, &mut result)?,
        38..=42 => call_uncertain(function, args, &a, &mut result)?,
        12..=14 | 18 => call_calculus_roots(function, &a, &mut result)?,
        15 | 16 => call_binary_algebra(function, args, &a, &mut result)?,
        21 | 22 => call_monomial_from(function, &a, &mut result)?,
        23 => call_monomial_to(&a, &mut result)?,
        24..=26 | 31 => call_calculus_at(function, args, &a, &mut result)?,
        27 | 28 => call_weights(function, args, &mut result)?,
        29 | 30 => call_barycentric_at(function, &a, &mut result)?,
        32 | 33 => call_construct_binary(function, args, &a, &mut result)?,
        17 => call_eigenvalues(args, &a, &mut result)?,
        19 | 20 => call_construct_fn(function, args, &a, &mut result)?,
        43..=45 => call_minimax(function, args, &a, &mut result)?,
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

fn call_fast<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
    result.resize(a.len(), T::ZERO);
    let mut work = vec![T::ZERO; t::fast_work_len::<T>(a.len()).unwrap_or(0)];
    match function {
        34 => t::values_to_coeffs_fast(a, result, &mut work),
        35 => t::values_first_to_coeffs_fast(a, result, &mut work),
        36 => t::coeffs_to_values_fast(a, result, &mut work),
        _ => t::coeffs_to_values_first_fast(a, result, &mut work),
    }?;
    Ok(())
}

/// Functions 38 to 42. The `std_dev` list follows the samples; the result holds the output and then its uncertainty.
fn call_uncertain<T: Float>(
    function: u32,
    args: &[f64],
    a: &[T],
    result: &mut Vec<T>,
) -> Result<(), Fault> {
    use ricemath_cheb::uncertainty as u;
    match function {
        38 | 39 => {
            let n = whole(at(args, 0)?, 16_777_216)?;
            let rest = tail(a, 1)?;
            if n > rest.len() {
                return Err(Fault::BadCall("n exceeds the list length"));
            }
            let (x, sd) = rest.split_at(n);
            let mut out = vec![T::ZERO; n];
            let mut out_std = vec![T::ZERO; n];
            if function == 38 {
                u::values_to_coeffs_u(x, sd, &mut out, &mut out_std)?;
            } else {
                u::coeffs_to_values_u(x, sd, &mut out, &mut out_std)?;
            }
            result.extend(out);
            result.extend(out_std);
        }
        40 => {
            let n = whole(at(args, 1)?, 16_777_216)?;
            let rest = tail(a, 2)?;
            if n > rest.len() {
                return Err(Fault::BadCall("n exceeds the list length"));
            }
            let (c, sd) = rest.split_at(n);
            let (v, s) = u::eval_series_u(c, sd, at(a, 0)?)?;
            result.push(v);
            result.push(s);
        }
        41 => {
            let r = u::amplitude_phase(at(a, 0)?, at(a, 1)?, at(a, 2)?, at(a, 3)?)?;
            result.extend([r.0, r.1, r.2, r.3]);
        }
        _ => {
            let n = whole(at(args, 0)?, 16_777_216)?;
            let wl = f64::from(
                u32::try_from(t::fast_work_len::<T>(n)?)
                    .map_err(|_| Fault::BadCall("work length too large"))?,
            );
            result.push(T::from_f64(wl));
        }
    }
    Ok(())
}

fn call_transform<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
    result.resize(a.len(), T::ZERO);
    match function {
        4 => t::values_to_coeffs(a, result),
        5 => t::coeffs_to_values(a, result),
        6 => t::values_first_to_coeffs(a, result),
        _ => t::coeffs_to_values_first(a, result),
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
        }
    }
    Ok(())
}

fn call_binary_algebra<T: Float>(
    function: u32,
    args: &[f64],
    a: &[T],
    result: &mut Vec<T>,
) -> Result<(), Fault> {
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
    }
    Ok(())
}

fn call_monomial_from<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
    result.resize(a.len() + usize::from(function == 21), T::ZERO);
    if function == 21 {
        algebra::series_multiply_x(a, result)?;
    } else {
        algebra::series_from_monomial(a, result)?;
    }
    Ok(())
}

fn call_monomial_to<T: Float>(a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
    result.resize(a.len(), T::ZERO);
    algebra::series_to_monomial(a, result, &mut vec![T::ZERO; 2 * a.len()])?;
    Ok(())
}

fn call_calculus_at<T: Float>(
    function: u32,
    args: &[f64],
    a: &[T],
    result: &mut Vec<T>,
) -> Result<(), Fault> {
    let interval = Interval::new(at(a, 0)?, at(a, 1)?)?;
    match function {
        24 => result.push(calculus::derivative_at(interval, tail(a, 3)?, at(a, 2)?)?),
        25 => {
            result.resize(a.len() - 3, T::ZERO);
            calculus::derivative_n(
                interval,
                tail(a, 3)?,
                whole(at(args, 2)?, 16_777_216)?,
                result,
            )?;
        }
        26 => result.push(calculus::integral_between(
            interval,
            tail(a, 4)?,
            at(a, 2)?,
            at(a, 3)?,
        )?),
        _ => {
            let n = a.len() - 2;
            let d = n.saturating_sub(1).min(256);
            result.extend(roots::series_extrema(
                interval,
                tail(a, 2)?,
                &mut vec![T::ZERO; n + d * d + 2 * d],
            )?);
        }
    }
    Ok(())
}

fn call_weights<T: Float>(function: u32, args: &[f64], result: &mut Vec<T>) -> Result<(), Fault> {
    result.resize(whole(at(args, 0)?, 16_777_216)?, T::ZERO);
    if function == 27 {
        calculus::clenshaw_curtis_weights(result)?;
    } else {
        calculus::fejer_weights(result)?;
    }
    Ok(())
}

fn call_barycentric_at<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
    result.push(if function == 29 {
        b::barycentric_derivative(tail(a, 1)?, at(a, 0)?)?
    } else {
        b::barycentric_derivative_first(tail(a, 1)?, at(a, 0)?)?
    });
    Ok(())
}

fn call_construct_binary<T: Float>(
    function: u32,
    args: &[f64],
    a: &[T],
    result: &mut Vec<T>,
) -> Result<(), Fault> {
    let n = whole(at(args, 0)?, 16_777_216)?;
    let na = whole(at(args, 1)?, 16_777_216)?;
    if na > a.len() - 2 {
        return Err(Fault::BadCall("na exceeds the list length"));
    }
    let (left, right) = tail(a, 2)?.split_at(na);
    result.resize(n, T::ZERO);
    let mut work = vec![T::ZERO; 2 * n];
    if function == 32 {
        construct::series_quotient(left, right, result, &mut work)?;
    } else {
        construct::series_compose(left, right, result, &mut work)?;
    }
    Ok(())
}

fn call_eigenvalues<T: Float>(args: &[f64], a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
    let n = whole(at(args, 0)?, 16_777_216)?;
    let mut h = tail(a, 1)?.to_vec();
    let mut im = vec![T::ZERO; n];
    result.resize(n, T::ZERO);
    eigen::hessenberg_eigenvalues(&mut h, n, result, &mut im)?;
    result.extend(im);
    Ok(())
}

fn call_construct_fn<T: Float>(
    function: u32,
    args: &[f64],
    a: &[T],
    result: &mut Vec<T>,
) -> Result<(), Fault> {
    let handle = u32::try_from(whole(at(args, 0)?, u32::MAX)?)
        .map_err(|_| Fault::BadCall("integer argument is outside its range"))?;
    let interval = Interval::new(at(a, 1)?, at(a, 2)?)?;
    let n = whole(at(args, if function == 19 { 3 } else { 4 })?, 16_777_216)?;
    let work_len = if function == 19 {
        n
    } else {
        whole(at(args, 5)?, 16_777_216)?
    };
    result.resize(n, T::ZERO);
    let mut work = vec![T::ZERO; work_len];
    let f = |t: T| T::from_f64(host_call(handle, t.to_f64()));
    if function == 19 {
        construct::from_fn(f, interval, result, &mut work)?;
    } else {
        let len = adaptive::from_fn_adaptive(f, interval, at(a, 3)?, result, &mut work)?;
        result.truncate(len);
    }
    Ok(())
}

/// Functions 43 to 45. `minimax` takes `[handle, a, b, degree, tol, max_iter]`, `minimax_weighted` takes
/// `[handle_f, handle_w, a, b, degree, tol, max_iter]` and `minimax_work_len` takes `[degree]`.
/// The result is the `degree + 1` coefficients, then `levelled_error`, `max_error`, `iterations`
/// and `status` (0 converged, 1 rounding limit). `minimax_work_len` gives one number.
fn call_minimax<T: Float>(
    function: u32,
    args: &[f64],
    a: &[T],
    result: &mut Vec<T>,
) -> Result<(), Fault> {
    let handle = |i: usize| {
        u32::try_from(whole(at(args, i)?, u32::MAX)?)
            .map_err(|_| Fault::BadCall("integer argument is outside its range"))
    };
    if function == 45 {
        let degree = whole(at(args, 0)?, 16_777_216)?;
        let len = u32::try_from(remez::minimax_work_len(degree)?)
            .map_err(|_| Fault::BadCall("integer argument is outside its range"))?;
        result.push(T::from_f64(f64::from(len)));
        return Ok(());
    }
    let weighted = function == 44;
    let k = usize::from(weighted);
    let hf = handle(0)?;
    let hw = if weighted { handle(1)? } else { 0 };
    let interval = Interval::new(at(a, 1 + k)?, at(a, 2 + k)?)?;
    let degree = whole(at(args, 3 + k)?, 16_777_216)?;
    let options = remez::MinimaxOptions {
        tol: at(a, 4 + k)?,
        max_iter: whole(at(args, 5 + k)?, 16_777_216)?,
    };
    result.resize(degree + 1, T::ZERO);
    let mut work = vec![T::ZERO; remez::minimax_work_len(degree)?];
    let f = |t: T| T::from_f64(host_call(hf, t.to_f64()));
    let r = if weighted {
        let w = |t: T| T::from_f64(host_call(hw, t.to_f64()));
        remez::minimax_weighted(f, w, interval, degree, options, result, &mut work)?
    } else {
        remez::minimax(
            f,
            interval.a(),
            interval.b(),
            degree,
            options,
            result,
            &mut work,
        )?
    };
    result.push(r.levelled_error);
    result.push(r.max_error);
    let steps = u32::try_from(r.iterations).unwrap_or(u32::MAX);
    result.push(T::from_f64(f64::from(steps)));
    result.push(T::from_f64(match r.status {
        remez::MinimaxStatus::Converged => 0.0,
        _ => 1.0,
    }));
    Ok(())
}

fn call_evaluate<T: Float>(function: u32, a: &[T], result: &mut Vec<T>) -> Result<(), Fault> {
    result.push(match function {
        2 => c::eval_series(tail(a, 1)?, at(a, 0)?),
        3 => c::eval_series_on(Interval::new(at(a, 0)?, at(a, 1)?)?, tail(a, 3)?, at(a, 2)?),
        10 => b::barycentric_eval(tail(a, 1)?, at(a, 0)?),
        _ => b::barycentric_eval_first(tail(a, 1)?, at(a, 0)?),
    }?);
    Ok(())
}

const ZERO: RmChebError = RmChebError {
    expected: 0,
    found: 0,
    status: 0,
    name: [0; 28],
    reason: [0; 80],
};
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    error: RmChebError,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), error: ZERO }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args
            .resize(usize::try_from(count).unwrap_or(usize::MAX), 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32) -> i32 {
    let args = STATE.with(|s| core::mem::take(&mut s.borrow_mut().args));
    let mut out = Vec::new();
    let error = match call::<T>(function, &args, &mut out) {
        Ok(()) => ZERO,
        Err(Fault::Core(e)) => RmChebError {
            status: error_status(&e),
            ..error_record(&e)
        },
        Err(Fault::BadCall(reason)) => {
            let mut record = RmChebError {
                status: RM_CHEB_WASM_BAD_CALL,
                ..ZERO
            };
            text(&mut record.reason, reason);
            record
        }
    };
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.out = out;
        s.error = error;
    });
    error.status
}
fn status_name(status: i32) -> *const c_char {
    if status == RM_CHEB_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_cheb_capi::rm_cheb_status_name(status)
    }
}
macro_rules! exports {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $doc:literal, $body:expr;)*) => {
        $(#[doc = $doc]
        // SAFETY: this is a unique ABI symbol; its body uses only safe Rust.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body })*
    };
}
exports! {
    rm_cheb_wasm_test_function(index: u32, t: f64) -> f64, "Evaluate a test function in f64.", test_function(index, t);
    rm_cheb_wasm_test_function_f32(index: u32, t: f32) -> f32, "Evaluate a test function in f32.", test_function(index, t);
    rm_cheb_wasm_args(count: u32) -> u32, "Set the zero-filled argument list and return its address.", address(args_ptr(count));
    rm_cheb_wasm_call(function: u32) -> i32, "Call a routine with f64 inputs.", run::<f64>(function);
    rm_cheb_wasm_call_f32(function: u32) -> i32, "Call a routine with float inputs rounded to f32.", run::<f32>(function);
    rm_cheb_wasm_result_ptr() -> u32, "Return the result list address.", STATE.with(|s| address(s.borrow().out.as_ptr()));
    rm_cheb_wasm_result_len() -> u32, "Return the result list length.", STATE.with(|s| count(s.borrow().out.len()));
    rm_cheb_wasm_error_ptr() -> u32, "Return the error record address.", STATE.with(|s| address(core::ptr::from_ref(&s.borrow().error)));
    rm_cheb_wasm_function_count() -> u32, "Return the number of named functions.", count(FUNCTION_NAMES.len());
    rm_cheb_wasm_function_name(function: u32) -> u32, "Return a function name address, or zero for an unknown number.", FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0, |name| address(name.as_ptr()));
    rm_cheb_wasm_status_name(status: i32) -> u32, "Return a status name address.", address(status_name(status));
    rm_cheb_wasm_version() -> u32, "Return the core version string address.", address(ricemath_cheb_capi::rm_cheb_version());
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_cheb::{barycentric as b, clenshaw as c, points as p, transform as t};

    fn same<T: Float>(number: u32, args: &[f64], expected: &[T]) {
        let mut out = vec![99.0];
        call::<T>(number, args, &mut out).unwrap();
        assert_eq!(out.len(), expected.len());
        for (actual, expected) in out.iter().zip(expected) {
            assert_eq!(actual.to_bits(), expected.to_f64().to_bits());
        }
    }
    fn seed<T: Float>() {
        let points_first: fn(&mut [T]) -> Result<(), Error> = p::chebyshev_points_first;
        let values_to_coeffs: fn(&[T], &mut [T]) -> Result<(), Error> = t::values_to_coeffs;
        for (number, routine) in [
            (0, points_first),
            (1, p::chebyshev_points_second::<T>),
            (8, b::barycentric_weights_first::<T>),
            (9, b::barycentric_weights_second::<T>),
        ] {
            let mut out = [T::ZERO; 5];
            routine(&mut out).unwrap();
            same::<T>(number, &[5.0], &out);
        }
        macro_rules! scalar {
            ($number:literal, $args:expr, $value:expr) => {
                same::<T>($number, $args, &[$value.unwrap()]);
            };
        }
        let coeffs = [0.5, -0.25, 0.125].map(T::from_f64);
        scalar!(
            2,
            &[0.3, 0.5, -0.25, 0.125],
            c::eval_series(&coeffs, T::from_f64(0.3))
        );
        let interval = Interval::new(T::ZERO, T::from_f64(2.0)).unwrap();
        scalar!(
            3,
            &[0.0, 2.0, 1.5, 0.5, -0.25, 0.125],
            c::eval_series_on(interval, &coeffs, T::from_f64(1.5))
        );
        let input = [1.0, 2.0, 4.0, 3.0].map(T::from_f64);
        for (number, routine) in [
            (4, values_to_coeffs),
            (5, t::coeffs_to_values::<T>),
            (6, t::values_first_to_coeffs::<T>),
            (7, t::coeffs_to_values_first::<T>),
        ] {
            let mut out = [T::ZERO; 4];
            routine(&input, &mut out).unwrap();
            same::<T>(number, &[1.0, 2.0, 4.0, 3.0], &out);
        }
        let values = [2.0, 5.0, 7.0].map(T::from_f64);
        scalar!(
            10,
            &[0.25, 2.0, 5.0, 7.0],
            b::barycentric_eval(&values, T::from_f64(0.25))
        );
        scalar!(
            11,
            &[0.25, 2.0, 5.0, 7.0],
            b::barycentric_eval_first(&values, T::from_f64(0.25))
        );
    }
    fn calculus_algebra_roots<T: Float>() {
        use ricemath_cheb::{algebra as al, calculus as ca, eigen, roots};
        let iv = Interval::new(T::ZERO, T::from_f64(4.0)).unwrap();
        let coeffs = [1.0, 4.0, 0.5].map(T::from_f64);
        let mut d = [T::ZERO; 3];
        ca::derivative(iv, &coeffs, &mut d).unwrap();
        same::<T>(12, &[0.0, 4.0, 1.0, 4.0, 0.5], &d);
        let mut integral = [T::ZERO; 4];
        ca::integral(iv, &coeffs, &mut integral).unwrap();
        same::<T>(13, &[0.0, 4.0, 1.0, 4.0, 0.5], &integral);
        same::<T>(
            14,
            &[0.0, 4.0, 1.0, 4.0, 0.5],
            &[ca::definite_integral(iv, &coeffs).unwrap()],
        );
        let a = [1.0, 2.0].map(T::from_f64);
        let b = [T::from_f64(3.0)];
        let mut sum = [T::ZERO; 2];
        al::series_add(&a, &b, &mut sum).unwrap();
        same::<T>(15, &[2.0, 1.0, 2.0, 3.0], &sum);
        let mut product = [T::ZERO; 3];
        al::series_multiply(&a, &[T::from_f64(3.0), T::HALF], &mut product).unwrap();
        same::<T>(16, &[3.0, 2.0, 1.0, 2.0, 3.0, 0.5], &product);
        al::series_multiply_x(&a, &mut product).unwrap();
        same::<T>(21, &[1.0, 2.0], &product);
        al::series_from_monomial(&a, &mut sum).unwrap();
        same::<T>(22, &[1.0, 2.0], &sum);
        let mut h = [0.0, -1.0, 1.0, 0.0].map(T::from_f64);
        let mut re = [T::ZERO; 2];
        let mut im = re;
        eigen::hessenberg_eigenvalues(&mut h, 2, &mut re, &mut im).unwrap();
        same::<T>(
            17,
            &[2.0, 0.0, -1.0, 1.0, 0.0],
            &[re[0], re[1], im[0], im[1]],
        );
        for args in [&[-1.0, 1.0, 0.25, 1.0][..], &[-1.0, 1.0, 0.0, 0.0, 1.0]] {
            let coeffs: Vec<T> = args[2..].iter().copied().map(T::from_f64).collect();
            let mut out = [T::ZERO; 2];
            let mut work = [T::ZERO; 8];
            let n = roots(Interval::unit(), &coeffs, &mut out, &mut work).unwrap();
            same::<T>(18, args, &out[..n]);
        }
    }
    fn extension_bits<T: Float>() {
        use ricemath_cheb::{algebra, barycentric, calculus, construct, roots};
        let weights: fn(&mut [T]) -> Result<(), Error> = calculus::clenshaw_curtis_weights;
        let iv = Interval::unit();
        let c = [T::ONE, T::HALF, T::HALF];
        let mut out = [T::ZERO; 3];
        algebra::series_to_monomial(&c, &mut out, &mut [T::ZERO; 6]).unwrap();
        same::<T>(23, &[1.0, 0.5, 0.5], &out);
        same::<T>(
            24,
            &[-1.0, 1.0, 0.25, 1.0, 0.5, 0.5],
            &[calculus::derivative_at(iv, &c, T::from_f64(0.25)).unwrap()],
        );
        calculus::derivative_n(iv, &c, 2, &mut out).unwrap();
        same::<T>(25, &[-1.0, 1.0, 2.0, 1.0, 0.5, 0.5], &out);
        same::<T>(
            26,
            &[-1.0, 1.0, -0.5, 0.25, 1.0, 0.5, 0.5],
            &[calculus::integral_between(iv, &c, -T::HALF, T::from_f64(0.25)).unwrap()],
        );
        for (id, f) in [(27, weights), (28, calculus::fejer_weights::<T>)] {
            f(&mut out).unwrap();
            same::<T>(id, &[3.0], &out);
        }
        same::<T>(
            29,
            &[0.25, 1.0, 0.5, 0.5],
            &[barycentric::barycentric_derivative(&c, T::from_f64(0.25)).unwrap()],
        );
        same::<T>(
            30,
            &[0.25, 1.0, 0.5, 0.5],
            &[barycentric::barycentric_derivative_first(&c, T::from_f64(0.25)).unwrap()],
        );
        let e = roots::series_extrema(iv, &c, &mut [T::ZERO; 11]).unwrap();
        same::<T>(31, &[-1.0, 1.0, 1.0, 0.5, 0.5], &e);
        construct::series_quotient(&c, &[T::TWO], &mut out, &mut [T::ZERO; 6]).unwrap();
        same::<T>(32, &[3.0, 3.0, 1.0, 0.5, 0.5, 2.0], &out);
        construct::series_compose(&c, &[T::ZERO, T::ONE], &mut out, &mut [T::ZERO; 6]).unwrap();
        same::<T>(33, &[3.0, 3.0, 1.0, 0.5, 0.5, 0.0, 1.0], &out);
    }
    #[test]
    fn extensions_match_core_bits() {
        extension_bits::<f64>();
        extension_bits::<f32>();
    }
    #[test]
    fn calculus_algebra_roots_f64() {
        calculus_algebra_roots::<f64>();
    }
    #[test]
    fn calculus_algebra_roots_f32() {
        calculus_algebra_roots::<f32>();
    }
    fn construction<T: Float>(tol: f64) {
        use ricemath_cheb::{adaptive, construct};
        set_host_stand_in(Some(|_, t| t * t));
        let square = |t: T| T::from_f64(t.to_f64() * t.to_f64());
        let mut coeffs = [T::ZERO; 5];
        let mut work = [T::ZERO; 5];
        construct::from_fn(
            square,
            Interval::new(T::ZERO, T::TWO).unwrap(),
            &mut coeffs,
            &mut work,
        )
        .unwrap();
        same::<T>(19, &[0.0, 0.0, 2.0, 5.0], &coeffs);
        let mut coeffs = [T::ZERO; 33];
        let mut work = coeffs;
        let n = adaptive::from_fn_adaptive(
            square,
            Interval::unit(),
            T::from_f64(tol),
            &mut coeffs,
            &mut work,
        )
        .unwrap();
        assert_eq!(n, 3);
        same::<T>(20, &[0.0, -1.0, 1.0, tol, 33.0, 33.0], &coeffs[..n]);
        let t = T::from_f64(0.3);
        assert_eq!(
            test_function(3, t).to_f64().to_bits(),
            t.exp().to_f64().to_bits()
        );
        let t = T::from_f64(0.2);
        assert_eq!(
            test_function(4, t).to_f64().to_bits(),
            (T::ONE / (T::ONE + T::from_f64(25.0) * t * t))
                .to_f64()
                .to_bits()
        );
        for index in [8, 9] {
            assert!(test_function(index, t).to_f64().is_nan());
        }
        set_host_stand_in(Some(|_, t| test_function(8, t)));
        for (number, args, status, name) in [
            (19, &[0.0, 0.0, 2.0, 5.0][..], 1, "f"),
            (20, &[0.0, -1.0, 1.0, tol, 32.0, 33.0], 4, "coeffs"),
        ] {
            args_ptr(u32::try_from(args.len()).unwrap());
            STATE.with(|s| s.borrow_mut().args.copy_from_slice(args));
            assert_eq!(run::<T>(number), status);
            STATE.with(|s| {
                let s = s.borrow();
                assert_eq!(s.out, Vec::<f64>::new());
                assert_eq!(
                    &s.error.name[..name.len()],
                    name.as_bytes()
                        .iter()
                        .map(|b| c_char::from_ne_bytes([*b]))
                        .collect::<Vec<_>>()
                );
            });
        }
        set_host_stand_in(None);
        assert!(host_call(0, 1.0).is_nan());
    }
    #[test]
    fn construction_f64() {
        construction::<f64>(1e-12);
    }
    #[test]
    fn construction_f32() {
        construction::<f32>(1e-6);
    }
    #[test]
    fn callback_reentry() {
        set_host_stand_in(Some(|handle, t| {
            assert_eq!(handle, u32::MAX);
            assert_eq!(invoke(2, &[0.0, 7.0]).0, 0);
            assert_eq!(
                rm_cheb_wasm_test_function(1, t).to_bits(),
                (2.0 * t - 1.0).to_bits()
            );
            assert_eq!(
                rm_cheb_wasm_test_function_f32(1, <f32 as Float>::from_f64(t)).to_bits(),
                (2.0 * <f32 as Float>::from_f64(t) - 1.0).to_bits()
            );
            t * t
        }));
        assert_eq!(invoke(19, &[f64::from(u32::MAX), 0.0, 2.0, 5.0]).0, 0);
        assert_eq!(rm_cheb_wasm_result_len(), 5);
        set_host_stand_in(None);
    }
    #[test]
    fn minimax_replays_reference_rows() {
        set_host_stand_in(Some(
            |handle, t| if handle == 0 { t.exp() } else { (-t).exp() },
        ));
        let data = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/data/remez.tsv"
        ))
        .unwrap();
        let mut rows = 0;
        for line in data.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            if f[0] != "exp" && f[0] != "exp_rel" {
                continue;
            }
            let (a, b): (f64, f64) = (f[1].parse().unwrap(), f[2].parse().unwrap());
            let n: usize = f[3].parse().unwrap();
            let e_ref: f64 = f[4].parse().unwrap();
            let mut out = vec![];
            if f[0] == "exp" {
                call::<f64>(
                    43,
                    &[0.0, a, b, f64::from(u32::try_from(n).unwrap()), 1e-8, 60.0],
                    &mut out,
                )
                .unwrap();
            } else {
                call::<f64>(
                    44,
                    &[
                        0.0,
                        1.0,
                        a,
                        b,
                        f64::from(u32::try_from(n).unwrap()),
                        1e-8,
                        60.0,
                    ],
                    &mut out,
                )
                .unwrap();
            }
            assert_eq!(out.len(), n + 5);
            let (e, max) = (out[n + 1], out[n + 2]);
            assert!((e - e_ref).abs() <= 2e-8 * e_ref + 5e-14, "{line}");
            assert!(max >= e_ref - 1e-8 * e_ref - 5e-14, "{line}");
            for (k, s) in f[5].split(',').enumerate() {
                let want: f64 = s.parse().unwrap();
                assert!(
                    (out[k] - want).abs() <= 1e-7 * e_ref + 5e-14,
                    "{line} c[{k}]"
                );
            }
            rows += 1;
        }
        assert!(rows >= 16);
        let mut out = vec![];
        call::<f64>(45, &[2.0], &mut out).unwrap();
        assert_eq!(out, [30.0]);
        assert!(matches!(
            call::<f64>(45, &[51.0], &mut out),
            Err(Fault::Core(_))
        ));
        assert!(matches!(
            call::<f64>(43, &[0.0, 0.0, 1.0, 2.0, 0.0, 60.0], &mut out),
            Err(Fault::Core(_))
        ));
        set_host_stand_in(None);
    }
    #[test]
    fn new_call_errors() {
        for (number, args, status, name) in [
            (17, &[3.0, 0.0, -1.0, 1.0, 0.0][..], 3, "h"),
            (15, &[5.0, 1.0, 2.0], 100, ""),
        ] {
            let mut out = vec![99.0];
            let actual = match call::<f32>(number, args, &mut out).unwrap_err() {
                Fault::Core(e) => error_status(&e),
                Fault::BadCall(_) => 100,
            };
            assert_eq!(actual, status);
            assert_eq!(out, Vec::<f64>::new());
            let (actual, record) = invoke(number, args);
            assert_eq!(actual, status);
            assert_eq!(
                record.name[0],
                c_char::from_ne_bytes([name.as_bytes().first().copied().unwrap_or(0)])
            );
        }
    }
    #[test]
    fn whole_numbers_at_binary_boundaries() {
        // Given binary boundaries, when decoded, then decimal integer parsing agrees.
        for exponent in 0..32 {
            let boundary = f64::from(1_u32 << exponent);
            for bits in [
                boundary.to_bits() - 1,
                boundary.to_bits(),
                boundary.to_bits() + 1,
            ] {
                let value = f64::from_bits(bits);
                let expected = value
                    .to_string()
                    .parse::<u32>()
                    .ok()
                    .map(|n| usize::try_from(n).unwrap());
                assert_eq!(whole(value, u32::MAX).ok(), expected);
            }
        }
        for value in [0.0, -0.0] {
            assert_eq!(whole(value, u32::MAX).unwrap(), 0);
        }
        assert_eq!(
            whole(f64::from(u32::MAX), u32::MAX).unwrap(),
            usize::try_from(u32::MAX).unwrap()
        );
        for value in [
            f64::NAN,
            f64::INFINITY,
            -1.0,
            f64::from(u32::MAX) + 1.0,
            f64::from_bits(1),
        ] {
            assert!(whole(value, u32::MAX).is_err());
        }
        assert_eq!(whole(16_777_216.0, 16_777_216).unwrap(), 16_777_216);
        assert!(whole(16_777_217.0, 16_777_216).is_err());
    }
    #[test]
    fn integer_limits_and_empty_results() {
        for (number, args) in [
            (15, &[1.5, 1.0, 2.0][..]),
            (16, &[16_777_217.0, 1.0, 1.0, 2.0]),
            (17, &[f64::NAN]),
            (19, &[4_294_967_296.0, 0.0, 1.0, 5.0]),
            (19, &[-1.0, 0.0, 1.0, 5.0]),
            (19, &[0.5, 0.0, 1.0, 5.0]),
            (20, &[0.0, -1.0, 1.0, 1e-6, 33.0, f64::INFINITY]),
        ] {
            for routine in [call::<f64>, call::<f32>] {
                let mut out = vec![99.0];
                assert!(matches!(
                    routine(number, args, &mut out),
                    Err(Fault::BadCall(_))
                ));
                assert_eq!(out, Vec::<f64>::new());
            }
        }
        same::<f64>(18, &[-1.0, 1.0, 3.0], &[]);
        same::<f32>(18, &[-1.0, 1.0, 3.0], &[]);
    }
    #[test]
    fn seed_f64() {
        seed::<f64>();
    }
    #[test]
    fn seed_f32() {
        seed::<f32>();
    }
    fn invoke(number: u32, args: &[f64]) -> (i32, RmChebError) {
        args_ptr(u32::try_from(args.len()).unwrap());
        STATE.with(|s| s.borrow_mut().args.copy_from_slice(args));
        let status = run::<f64>(number);
        STATE.with(|s| {
            let s = s.borrow();
            if status != 0 {
                assert_eq!(s.out, Vec::<f64>::new());
            }
            (status, s.error)
        })
    }
    #[test]
    fn record_layout_and_text() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmChebError>(), 128);
        assert_eq!(offset_of!(RmChebError, expected), 0);
        assert_eq!(offset_of!(RmChebError, found), 8);
        assert_eq!(offset_of!(RmChebError, status), 16);
        assert_eq!(offset_of!(RmChebError, name), 20);
        assert_eq!(offset_of!(RmChebError, reason), 48);
        let e = error_record(&Error::InvalidInput {
            name: "abcdefghijklmnopqrstuvwxyz0123456789",
            reason: "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz0123456789",
        });
        assert_eq!(e.name[26], c_char::from_ne_bytes(*b"0"));
        assert_eq!(e.name[27], 0);
        assert_eq!(e.reason[78], c_char::from_ne_bytes(*b"0"));
        assert_eq!(e.reason[79], 0);
    }
    #[test]
    fn errors_and_reset() {
        let e = Error::EmptySlice { name: "coeffs" };
        assert_eq!(invoke(2, &[0.3]), (5, error_record(&e)));
        assert_eq!(
            invoke(3, &[2.0, 1.0, 0.0, 1.0]).1.name[0],
            c_char::from_ne_bytes(*b"b")
        );
        assert_eq!(invoke(3, &[2.0, 1.0, 0.0, 1.0]).0, 1);
        assert_eq!(invoke(0, &[4098.0]).0, 2);
        for (number, args) in [
            (24, &[][..]),
            (0, &[]),
            (0, &[1.5]),
            (0, &[-1.0]),
            (0, &[f64::NAN]),
            (0, &[f64::INFINITY]),
            (0, &[16_777_217.0]),
            (2, &[]),
            (3, &[0.0, 1.0]),
            (10, &[]),
            (11, &[]),
        ] {
            let (status, record) = invoke(number, args);
            assert_eq!(status, 100);
            assert_eq!(record.status, 100);
            assert_ne!(record.reason[0], 0);
        }
        assert_eq!(invoke(2, &[0.3, 1.0]), (0, ZERO));
        for number in (4..=7).chain(34..=37) {
            assert_eq!(invoke(number, &[]).0, 5);
        }
        for number in 10..=11 {
            assert_eq!(invoke(number, &[0.25]).0, 5);
        }
    }
    #[test]
    fn names_and_version() {
        assert_eq!(FUNCTION_NAMES.len(), 46);
        assert_eq!(FUNCTION_NAMES[0], c"chebyshev_points_first");
        assert_eq!(FUNCTION_NAMES[20], c"from_fn_adaptive");
        assert_eq!(rm_cheb_wasm_function_count(), 46);
        assert_eq!(rm_cheb_wasm_function_name(46), 0);
        // Compare the text, not the address: equal C strings may live at different addresses.
        assert_eq!(
            // SAFETY: status_name returns a static zero-terminated string for every status.
            unsafe { CStr::from_ptr(status_name(100)) }.to_bytes(),
            c"bad_call".to_bytes()
        );
        assert_eq!(
            // SAFETY: the C library returns a static zero-terminated version string.
            unsafe { CStr::from_ptr(ricemath_cheb_capi::rm_cheb_version()) }
                .to_str()
                .unwrap(),
            ricemath_cheb::VERSION
        );
    }
}
