//! WebAssembly boundary for Chebyshev routines.
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_cheb::{barycentric as b, clenshaw as c, points as p, transform as t};
    use std::ffi::CStr;

    fn same<T: Float>(number: u32, args: &[f64], expected: &[T]) {
        let mut out = vec![99.0];
        call::<T>(number, args, &mut out).unwrap();
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>());
    }
    fn seed<T: Float>() {
        for (number, routine) in [(0, p::chebyshev_points_first::<T> as fn(&mut [T]) -> _),
            (1, p::chebyshev_points_second::<T>), (8, b::barycentric_weights_first::<T>),
            (9, b::barycentric_weights_second::<T>)] {
            let mut out = [T::ZERO; 5];
            routine(&mut out).unwrap();
            same::<T>(number, &[5.0], &out);
        }
        let coeffs = [0.5, -0.25, 0.125].map(T::from_f64);
        same::<T>(2, &[0.3, 0.5, -0.25, 0.125], &[c::eval_series(&coeffs, T::from_f64(0.3)).unwrap()]);
        same::<T>(3, &[0.0, 2.0, 1.5, 0.5, -0.25, 0.125],
            &[c::eval_series_on(Interval::new(T::ZERO, T::from_f64(2.0)).unwrap(), &coeffs, T::from_f64(1.5)).unwrap()]);
        let input = [1.0, 2.0, 4.0, 3.0].map(T::from_f64);
        for (number, routine) in [(4, t::values_to_coeffs::<T> as fn(&[T], &mut [T]) -> _),
            (5, t::coeffs_to_values::<T>), (6, t::values_first_to_coeffs::<T>), (7, t::coeffs_to_values_first::<T>)] {
            let mut out = [T::ZERO; 4];
            routine(&input, &mut out).unwrap();
            same::<T>(number, &[1.0, 2.0, 4.0, 3.0], &out);
        }
        let values = [2.0, 5.0, 7.0].map(T::from_f64);
        same::<T>(10, &[0.25, 2.0, 5.0, 7.0], &[b::barycentric_eval(&values, T::from_f64(0.25)).unwrap()]);
        same::<T>(11, &[0.25, 2.0, 5.0, 7.0], &[b::barycentric_eval_first(&values, T::from_f64(0.25)).unwrap()]);
    }
    #[test]
    fn seed_f64() { seed::<f64>(); }
    #[test]
    fn seed_f32() { seed::<f32>(); }
    fn invoke(number: u32, args: &[f64]) -> (i32, RmChebError) {
        args_ptr(args.len() as u32);
        STATE.with(|s| s.borrow_mut().args.copy_from_slice(args));
        let status = run::<f64>(number);
        STATE.with(|s| { let s = s.borrow(); if status != 0 { assert!(s.out.is_empty()); } (status, s.error) })
    }
    #[test]
    fn errors_and_reset() {
        let e = ricemath_cheb::Error::EmptySlice { name: "coeffs" };
        assert_eq!(invoke(2, &[0.3]), (5, error_record(&e)));
        assert_eq!(invoke(3, &[2.0, 1.0, 0.0, 1.0]).1.name[0], b'b' as _);
        assert_eq!(invoke(3, &[2.0, 1.0, 0.0, 1.0]).0, 1);
        assert_eq!(invoke(0, &[4098.0]).0, 2);
        for (number, args) in [(21, &[][..]), (12, &[]), (0, &[]), (0, &[1.5]),
            (0, &[-1.0]), (0, &[f64::NAN]), (0, &[f64::INFINITY]), (0, &[16777217.0]),
            (2, &[]), (3, &[0.0, 1.0]), (10, &[]), (11, &[])] {
            let (status, record) = invoke(number, args);
            assert_eq!(status, 100);
            assert_eq!(record.status, 100);
            assert_ne!(record.reason[0], 0);
        }
        assert_eq!(invoke(2, &[0.3, 1.0]), (0, ZERO));
        for number in 4..=7 { assert_eq!(invoke(number, &[]).0, 5); }
        for number in 10..=11 { assert_eq!(invoke(number, &[0.25]).0, 5); }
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
        assert_eq!(unsafe { CStr::from_ptr(ricemath_cheb_capi::rm_cheb_version()) }.to_str().unwrap(), ricemath_cheb::VERSION);
    }
}
