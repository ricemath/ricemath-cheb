#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::CStr, mem::{size_of, offset_of}, ptr};
    fn input<T>(v: &[T]) -> RmChebSlice<T> { RmChebSlice { ptr: v.as_ptr(), len: v.len() } }
    fn output<T>(v: &mut [T]) -> RmChebSliceMut<T> { RmChebSliceMut { ptr: v.as_mut_ptr(), len: v.len() } }
    fn last() -> RmChebError {
        let mut e = ZERO;
        // SAFETY: e is writable for one record.
        assert_eq!(unsafe { rm_cheb_last_error(&mut e) }, 0); e
    }
    fn text(v: &[c_char]) -> Vec<u8> { v.iter().take_while(|&&b| b != 0).map(|&b| b as u8).collect() }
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
        assert_eq!((offset_of!(RmChebError, found), offset_of!(RmChebError, status), offset_of!(RmChebError, name), offset_of!(RmChebError, reason)), (8, 16, 20, 48));
        if size_of::<usize>() == 8 { assert_eq!((size_of::<RmChebSlice<f64>>(), offset_of!(RmChebSlice<f64>, len)), (16, 8)); }
        assert_eq!((size_of::<RmChebInterval<f64>>(), offset_of!(RmChebInterval<f64>, b)), (16, 8));
        assert_eq!((size_of::<RmChebInterval<f32>>(), offset_of!(RmChebInterval<f32>, b)), (8, 4));
        for (i, s) in ["ok", "invalid_input", "too_large", "length_mismatch", "slice_too_short", "empty_slice", "no_convergence", "null_pointer", "panic", "unknown_error"].iter().enumerate() {
            // SAFETY: status names and version are static nul-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_cheb_status_name(i as i32)) }.to_str().unwrap(), *s);
        }
        // SAFETY: both functions return static nul-terminated strings.
        unsafe { assert_eq!(CStr::from_ptr(rm_cheb_status_name(99)), c"unknown"); assert_eq!(CStr::from_ptr(rm_cheb_version()).to_str().unwrap(), ricemath_cheb::VERSION); }
    }
}
