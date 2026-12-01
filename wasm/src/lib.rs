//! A thin WebAssembly boundary for Chebyshev routines. One instance is for one thread.
//! A Rust panic is a trap (`WebAssembly.RuntimeError`). The module allocates its lists.
use ricemath_cheb::{Float, Interval};
use ricemath_cheb_capi::{RmChebError, error_record, error_status};
use std::{
    cell::RefCell,
    ffi::{CStr, c_char},
};

/// The function number is the index in this list.
pub const FUNCTION_NAMES: [&CStr; 21] = [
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
    use ricemath_cheb::{barycentric as b, clenshaw as c, points as p, transform as t};
    let fixed = match function {
        0..=2 | 8..=11 => 1,
        3 => 3,
        4..=7 => 0,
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
                return Err(Fault::BadCall(
                    "length must be a whole number from 0 to 16777216",
                ));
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
        _ => result.push(match function {
            2 => c::eval_series(&a[1..], a[0]),
            3 => c::eval_series_on(Interval::new(a[0], a[1])?, &a[3..], a[2]),
            10 => b::barycentric_eval(&a[1..], a[0]),
            _ => b::barycentric_eval_first(&a[1..], a[0]),
        }?),
    }
    *out = result.into_iter().map(T::to_f64).collect();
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
        s.args.resize(count as usize, 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32) -> i32 {
    let args = STATE.with(|s| std::mem::take(&mut s.borrow_mut().args));
    let mut out = Vec::new();
    let error = match call::<T>(function, &args, &mut out) {
        Ok(()) => ZERO,
        Err(Fault::Core(e)) => {
            out.clear();
            let mut record = error_record(&e);
            record.status = error_status(&e);
            record
        }
        Err(Fault::BadCall(reason)) => {
            out.clear();
            let mut record = RmChebError {
                status: RM_CHEB_WASM_BAD_CALL,
                ..ZERO
            };
            for (dest, src) in record.reason[..79].iter_mut().zip(reason.bytes()) {
                *dest = src as c_char;
            }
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
    rm_cheb_wasm_args(count: u32) -> u32, "Set the zero-filled argument list and return its address.", args_ptr(count) as usize as u32;
    rm_cheb_wasm_call(function: u32) -> i32, "Call a routine with f64 inputs.", run::<f64>(function);
    rm_cheb_wasm_call_f32(function: u32) -> i32, "Call a routine with float inputs rounded to f32.", run::<f32>(function);
    rm_cheb_wasm_result_ptr() -> u32, "Return the result list address.", STATE.with(|s| s.borrow().out.as_ptr() as usize as u32);
    rm_cheb_wasm_result_len() -> u32, "Return the result list length.", STATE.with(|s| s.borrow().out.len() as u32);
    rm_cheb_wasm_error_ptr() -> u32, "Return the error record address.", STATE.with(|s| (&s.borrow().error as *const RmChebError) as usize as u32);
    rm_cheb_wasm_function_count() -> u32, "Return the number of named functions.", FUNCTION_NAMES.len() as u32;
    rm_cheb_wasm_function_name(function: u32) -> u32, "Return a function name address, or zero for an unknown number.", FUNCTION_NAMES.get(function as usize).map_or(0, |name| name.as_ptr() as usize as u32);
    rm_cheb_wasm_status_name(status: i32) -> u32, "Return a status name address.", status_name(status) as usize as u32;
    rm_cheb_wasm_version() -> u32, "Return the core version string address.", ricemath_cheb_capi::rm_cheb_version() as usize as u32;
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_cheb::{barycentric as b, clenshaw as c, points as p, transform as t};
    use std::ffi::CStr;

    fn same<T: Float>(number: u32, args: &[f64], expected: &[T]) {
        let mut out = vec![99.0];
        call::<T>(number, args, &mut out).unwrap();
        assert_eq!(
            out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            expected
                .iter()
                .map(|v| v.to_f64().to_bits())
                .collect::<Vec<_>>()
        );
    }
    fn seed<T: Float>() {
        for (number, routine) in [
            (0, p::chebyshev_points_first::<T> as fn(&mut [T]) -> _),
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
            (4, t::values_to_coeffs::<T> as fn(&[T], &mut [T]) -> _),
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
    #[test]
    fn seed_f64() {
        seed::<f64>();
    }
    #[test]
    fn seed_f32() {
        seed::<f32>();
    }
    fn invoke(number: u32, args: &[f64]) -> (i32, RmChebError) {
        args_ptr(args.len() as u32);
        STATE.with(|s| s.borrow_mut().args.copy_from_slice(args));
        let status = run::<f64>(number);
        STATE.with(|s| {
            let s = s.borrow();
            if status != 0 {
                assert!(s.out.is_empty());
            }
            (status, s.error)
        })
    }
    #[test]
    fn errors_and_reset() {
        let e = ricemath_cheb::Error::EmptySlice { name: "coeffs" };
        assert_eq!(invoke(2, &[0.3]), (5, error_record(&e)));
        assert_eq!(invoke(3, &[2.0, 1.0, 0.0, 1.0]).1.name[0], b'b' as _);
        assert_eq!(invoke(3, &[2.0, 1.0, 0.0, 1.0]).0, 1);
        assert_eq!(invoke(0, &[4098.0]).0, 2);
        for (number, args) in [
            (21, &[][..]),
            (12, &[]),
            (0, &[]),
            (0, &[1.5]),
            (0, &[-1.0]),
            (0, &[f64::NAN]),
            (0, &[f64::INFINITY]),
            (0, &[16777217.0]),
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
        for number in 4..=7 {
            assert_eq!(invoke(number, &[]).0, 5);
        }
        for number in 10..=11 {
            assert_eq!(invoke(number, &[0.25]).0, 5);
        }
    }
    #[test]
    fn names_and_version() {
        assert_eq!(FUNCTION_NAMES.len(), 21);
        assert_eq!(FUNCTION_NAMES[0], c"chebyshev_points_first");
        assert_eq!(FUNCTION_NAMES[20], c"from_fn_adaptive");
        assert_eq!(rm_cheb_wasm_function_count(), 21);
        assert_eq!(rm_cheb_wasm_function_name(21), 0);
        assert_eq!(status_name(100), c"bad_call".as_ptr());
        // SAFETY: the C library returns a static zero-terminated version string.
        assert_eq!(
            unsafe { CStr::from_ptr(ricemath_cheb_capi::rm_cheb_version()) }
                .to_str()
                .unwrap(),
            ricemath_cheb::VERSION
        );
    }
}
