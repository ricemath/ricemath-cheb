//! Replay callback inputs through the core and the C boundary.
use ricemath_cheb::{Error, Float, Interval};
use ricemath_cheb_capi::*;
use std::ffi::{CStr, c_void};

// These formulas and their operation order come from tests/common/mod.rs::func.
fn named<T: Float>(name: &str) -> fn(T) -> T {
    match name {
        "const3" => |t: T| t * T::ZERO + T::from_f64(3.0),
        "line" => |t: T| T::TWO * t - T::ONE,
        "poly5" => |t: T| ((t * t - T::TWO) * t * t + T::HALF) * t,
        "exp" => |t: T| t.exp(),
        "runge" => |t: T| T::ONE / (T::ONE + T::from_f64(25.0) * t * t),
        "nearpole" => |t: T| T::ONE / (T::from_f64(1.0625) - t),
        "abs" => |t: T| t.abs(),
        "osc" => |t: T| (T::from_f64(6.0) * t).sin(),
        "nan" => |_: T| T::from_f64(f64::NAN),
        _ => panic!("unknown function {name}"),
    }
}
struct Probe<T> {
    f: fn(T) -> T,
    calls: usize,
}
fn output<T>(s: &mut [T]) -> RmChebSliceMut<T> {
    RmChebSliceMut {
        ptr: if s.is_empty() {
            std::ptr::null_mut()
        } else {
            s.as_mut_ptr()
        },
        len: s.len(),
    }
}
fn record() -> RmChebError {
    let mut e = error_record(&Error::EmptySlice { name: "sentinel" });
    // SAFETY: e is live, aligned, and writable.
    assert_eq!(unsafe { rm_cheb_last_error(&mut e) }, 0);
    e
}
macro_rules! replay {
    ($test:ident, $t:ty, $suffix:literal, $trampoline:ident, $fixed:ident, $adaptive:ident) => {
        unsafe extern "C" fn $trampoline(t: $t, ctx: *mut c_void) -> $t {
            // SAFETY: each caller passes its exclusive live Probe of this type.
            let probe = unsafe { &mut *ctx.cast::<Probe<$t>>() };
            probe.calls += 1;
            (probe.f)(t)
        }
        #[test]
        fn $test() {
            let started = std::time::Instant::now();
            let mut failures = Vec::new();
            for (base, text) in [
                (
                    "coeffs",
                    include_str!(concat!("../../tests/fixtures/coeffs", $suffix, ".tsv")),
                ),
                (
                    "adaptive",
                    include_str!(concat!("../../tests/fixtures/adaptive", $suffix, ".tsv")),
                ),
            ] {
                let file = format!("{base}{}.tsv", $suffix);
                // Reader and decimal-to-type input rule from capi/tests/replay.rs.
                let mut lines = text
                    .lines()
                    .enumerate()
                    .filter(|(_, l)| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().unwrap().1.split('\t').collect();
                let mut count = 0;
                for (line, row) in lines {
                    let fields: Vec<_> = row.split('\t').collect();
                    assert_eq!(fields.len(), columns.len(), "{file}: row {}", line + 1);
                    let get = |name| fields[columns.iter().position(|&c| c == name).unwrap()];
                    let number = |name| get(name).parse::<f64>().unwrap() as $t;
                    let adaptive = base == "adaptive";
                    if !adaptive && get("kind") != "second" {
                        continue;
                    }
                    let (nc, nw) = if adaptive {
                        let cap = get("cap");
                        let (c, w) = cap.split_once('/').unwrap_or((cap, cap));
                        (c.parse::<usize>().unwrap(), w.parse::<usize>().unwrap())
                    } else {
                        let n = get("n").parse::<usize>().unwrap();
                        (n, n)
                    };
                    let iv = Interval::new(number("a"), number("b")).unwrap();
                    let tol = if adaptive { number("tol") } else { 0.0 };
                    let f = named::<$t>(get("function"));
                    let mut calls = 0;
                    let mut counted = |t| {
                        calls += 1;
                        f(t)
                    };
                    let (mut expected, mut work) = (vec![0.0; nc], vec![0.0; nw]);
                    let result = if adaptive {
                        ricemath_cheb::adaptive::from_fn_adaptive(
                            &mut counted,
                            iv,
                            tol,
                            &mut expected,
                            &mut work,
                        )
                    } else {
                        ricemath_cheb::construct::from_fn(
                            &mut counted,
                            iv,
                            &mut expected,
                            &mut work,
                        )
                        .map(|()| nc)
                    };
                    let (mut actual, mut scratch) = (vec![0.0; nc], vec![0.0; nw]);
                    let mut probe = Probe { f, calls: 0 };
                    let ctx = (&mut probe as *mut Probe<$t>).cast();
                    let interval = RmChebInterval {
                        a: iv.a(),
                        b: iv.b(),
                    };
                    let mut len = usize::MAX;
                    // SAFETY: the probe, count, and disjoint vectors live through the call.
                    let status = unsafe {
                        if adaptive {
                            $adaptive(
                                Some($trampoline),
                                ctx,
                                interval,
                                tol,
                                output(&mut actual),
                                output(&mut scratch),
                                &mut len,
                            )
                        } else {
                            $fixed(
                                Some($trampoline),
                                ctx,
                                interval,
                                output(&mut actual),
                                output(&mut scratch),
                            )
                        }
                    };
                    let e = record();
                    let at = format!(
                        "{file} {} {} row {}",
                        if adaptive {
                            "from_fn_adaptive"
                        } else {
                            "from_fn"
                        },
                        get("function"),
                        line + 1
                    );
                    let bits = |v: &[$t]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                    let status_ok = match &result {
                        Ok(n) => {
                            status == 0
                                && e == RmChebError {
                                    expected: 0,
                                    found: 0,
                                    status: 0,
                                    name: [0; 28],
                                    reason: [0; 80],
                                }
                                && (!adaptive || len == *n)
                        }
                        Err(err) => {
                            status == error_status(err)
                                && e == error_record(err)
                                && (!adaptive || len == usize::MAX)
                        }
                    };
                    if !status_ok {
                        failures.push(format!(
                            "{at}: status/length/record {status}, {len}, {e:?}; core {result:?}"
                        ));
                    }
                    if bits(&actual) != bits(&expected) {
                        failures.push(format!("{at}: coefficient bits differ"));
                    }
                    if probe.calls != calls || (!adaptive && result.is_ok() && probe.calls != nc) {
                        failures.push(format!("{at}: callback calls {} vs {calls}", probe.calls));
                    }
                    count += 1;
                }
                assert!(count > 0, "{file}: no replayed rows");
                println!("{file}: {count} rows");
            }
            for adaptive in [false, true] {
                for null in [false, true] {
                    let mut probe = Probe {
                        f: named::<$t>("nan"),
                        calls: 0,
                    };
                    let (mut c, mut w) = ([0.0; 33], [0.0; 33]);
                    let mut len = usize::MAX;
                    let ctx = (&mut probe as *mut Probe<$t>).cast();
                    let f = if null {
                        None
                    } else {
                        Some($trampoline as unsafe extern "C" fn($t, *mut c_void) -> $t)
                    };
                    let iv = RmChebInterval { a: -1.0, b: 1.0 };
                    // SAFETY: all buffers and the probe are live and exclusive.
                    let status = unsafe {
                        if adaptive {
                            $adaptive(f, ctx, iv, 0.001, output(&mut c), output(&mut w), &mut len)
                        } else {
                            $fixed(f, ctx, iv, output(&mut c), output(&mut w))
                        }
                    };
                    let e = record();
                    // SAFETY: the record name is a zero-terminated array.
                    let name = unsafe { CStr::from_ptr(e.name.as_ptr()) };
                    if status != if null { 7 } else { 1 }
                        || e.status != status
                        || name != c"f"
                        || probe.calls != usize::from(!null)
                    {
                        failures.push(format!(
                            "probe adaptive={adaptive} null={null}: {status}, {e:?}, calls {}",
                            probe.calls
                        ));
                    }
                }
            }
            println!(
                "{}: {:.3} seconds",
                stringify!($test),
                started.elapsed().as_secs_f64()
            );
            assert!(
                failures.is_empty(),
                "{} failed checks:\n{}",
                failures.len(),
                failures.join("\n")
            );
        }
    };
}
replay!(
    callbacks_f64,
    f64,
    "",
    trampoline,
    rm_cheb_from_fn,
    rm_cheb_from_fn_adaptive
);
replay!(
    callbacks_f32,
    f32,
    "_f32",
    trampoline_f32,
    rm_cheb_from_fn_f32,
    rm_cheb_from_fn_adaptive_f32
);
