//! Replay callback inputs through the core and the C boundary.
use core::ffi::c_void;
use ricemath_cheb::{Error, Float, Interval};
use ricemath_cheb_capi::*;

// These formulas and their operation order come from tests/common/mod.rs::func.
fn named<T: Float>(name: &str) -> Option<fn(T) -> T> {
    let f: fn(T) -> T = match name {
        "const3" => |t: T| t * T::ZERO + T::from_f64(3.0),
        "line" => |t: T| T::TWO * t - T::ONE,
        "poly5" => |t: T| ((t * t - T::TWO) * t * t + T::HALF) * t,
        "exp" => |t: T| t.exp(),
        "runge" => |t: T| T::ONE / (T::ONE + T::from_f64(25.0) * t * t),
        "nearpole" => |t: T| T::ONE / (T::from_f64(1.0625) - t),
        "abs" => |t: T| t.abs(),
        "osc" => |t: T| (T::from_f64(6.0) * t).sin(),
        "nan" => |_: T| T::from_f64(f64::NAN),
        _ => return None,
    };
    Some(f)
}
struct Probe<T> {
    f: fn(T) -> T,
    calls: usize,
}
fn filled_detail(byte: u8) -> RmChebErrorDetail {
    RmChebErrorDetail {
        code: i32::from_ne_bytes([byte; 4]),
        set: u32::from_ne_bytes([byte; 4]),
        expected: u64::from_ne_bytes([byte; 8]),
        found: u64::from_ne_bytes([byte; 8]),
        index: u64::from_ne_bytes([byte; 8]),
        expected_value: f64::from_ne_bytes([byte; 8]),
        found_value: f64::from_ne_bytes([byte; 8]),
        field: [core::ffi::c_char::from_ne_bytes([byte]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([byte]); 128],
    }
}
fn output<T>(s: &mut [T]) -> RmChebSliceMut<T> {
    RmChebSliceMut {
        ptr: if s.is_empty() {
            core::ptr::null_mut()
        } else {
            s.as_mut_ptr()
        },
        len: s.len(),
    }
}
fn expected_code(e: &Error, args: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (1, *name),
        Error::TooLarge { name, .. } => (2, *name),
        Error::LengthMismatch { name, .. } => (3, *name),
        Error::SliceTooShort { name, .. } => (4, *name),
        Error::EmptySlice { name } => (5, *name),
        Error::NoConvergence { .. } => (6, ""),
        _ => (9, ""),
    };
    let name = if matches!(name, "a" | "b") && args.contains(&"interval") {
        "interval"
    } else {
        name
    };
    kind + 256
        * args
            .iter()
            .position(|&arg| arg == name)
            .and_then(|p| i32::try_from(p + 1).ok())
            .unwrap_or(0)
}
macro_rules! replay {
    ($test:ident, $t:ty, $suffix:literal, $trampoline:ident, $fixed:ident, $adaptive:ident, $d:tt) => {
        mod $test {
        use super::*;
        type ReplayResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
        unsafe extern "C" fn $trampoline(t: $t, ctx: *mut c_void) -> $t {
            // SAFETY: each caller passes its exclusive live Probe of this type.
            let probe = unsafe { &mut *ctx.cast::<Probe<$t>>() };
            probe.calls += 1;
            (probe.f)(t)
        }
        #[test]
        fn replay() -> ReplayResult {
            let started = std::time::Instant::now();
            let mut failures = Vec::new();
            macro_rules! table {
                ($d base:literal) => { ($d base, include_str!(concat!("../../tests/fixtures/", $d base, $suffix, ".tsv"))) };
            }
            for (base, text) in [table!("coeffs"), table!("adaptive")] {
                replay_table(base, text, &mut failures)?;
            }
            probe_errors(&mut failures)?;
            println!("{}: {:.3} seconds", stringify!($test), started.elapsed().as_secs_f64());
            assert!(failures.is_empty(), "{} failed checks:\n{}", failures.len(), failures.join("\n"));
            Ok(())
        }
        fn replay_table(base: &str, text: &str, failures: &mut Vec<String>) -> ReplayResult {
                let file = format!("{base}{}.tsv", $suffix);
                // Reader and decimal-to-type input rule from capi/tests/replay.rs.
                let mut lines = text.lines().enumerate().filter(|(_, l)| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().ok_or("missing fixture columns")?.1.split('\t').collect();
                let mut count = 0;
                for (line, row) in lines {
                    replay_row(base, &file, line, row, &columns, failures)?;
                    count += 1;
                }
                assert!(count > 0, "{file}: no replayed rows");
                println!("{file}: {count} rows");
                Ok(())
        }
        fn replay_row(base: &str, file: &str, line: usize, row: &str, columns: &[&str], failures: &mut Vec<String>) -> ReplayResult {
                    let fields: Vec<_> = row.split('\t').collect();
                    assert_eq!(fields.len(), columns.len(), "{file}: row {}", line + 1);
                    let get = |name| -> ReplayResult<&str> {
                        let index = columns.iter().position(|&c| c == name).ok_or("missing fixture column")?;
                        Ok(*fields.get(index).ok_or("missing fixture field")?)
                    };
                    let number = |name| -> ReplayResult<$t> { Ok(<$t as Float>::from_f64(get(name)?.parse::<f64>()?)) };
                    let adaptive = base == "adaptive";
                    if !adaptive && get("kind")? != "second" { return Ok(()); }
                    let (nc, nw) = if adaptive {
                        let cap = get("cap")?;
                        let (c, w) = cap.split_once('/').unwrap_or((cap, cap));
                        (c.parse::<usize>()?, w.parse::<usize>()?)
                    } else {
                        let n = get("n")?.parse::<usize>()?;
                        (n, n)
                    };
                    let iv = Interval::new(number("a")?, number("b")?)?;
                    let tol = if adaptive { number("tol")? } else { 0.0 };
                    let f = named::<$t>(get("function")?).ok_or("unknown fixture function")?;
                    let mut calls = 0;
                    let mut counted = |t| { calls += 1; f(t) };
                    let (mut expected, mut work) = (vec![0.0; nc], vec![0.0; nw]);
                    let result = if adaptive {
                        ricemath_cheb::adaptive::from_fn_adaptive(&mut counted, iv, tol, &mut expected, &mut work)
                    } else {
                        ricemath_cheb::construct::from_fn(&mut counted, iv, &mut expected, &mut work)
                        .map(|()| nc)
                    };
                    let (mut actual, mut scratch) = (vec![0.0; nc], vec![0.0; nw]);
                    let mut probe = Probe { f, calls: 0 };
                    let ctx = core::ptr::from_mut(&mut probe).cast();
                    let interval = RmChebInterval { a: iv.a(), b: iv.b() };
                    let mut len = usize::MAX;
                    let mut detail = filled_detail(0xA5);
                    // SAFETY: the probe, count, and disjoint vectors live through the call.
                    let status = unsafe {
                        if adaptive {
                            $adaptive(Some($trampoline), ctx, interval, tol, output(&mut actual), output(&mut scratch), &raw mut len, &raw mut detail)
                        } else {
                            $fixed(Some($trampoline), ctx, interval, output(&mut actual), output(&mut scratch), &raw mut detail)
                        }
                    };
                    let routine = if adaptive { "from_fn_adaptive" } else { "from_fn" };
                    let at = format!("{file} {routine} {} row {}", get("function")?, line + 1);
                    let bits = |v: &[$t]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                    let args: &[&str] = if adaptive { &["f", "ctx", "interval", "tol", "coeffs", "work", "len"] } else { &["f", "ctx", "interval", "coeffs", "work"] };
                    let status_ok = match &result {
                        Ok(n) => status == 0 && (!adaptive || len == *n),
                        Err(err) => status == expected_code(err, args) && (!adaptive || len == usize::MAX),
                    };
                    let expected_detail = result.as_ref().err().map_or_else(|| filled_detail(0), |e| fault_of(e, args).detail());
                    assert_eq!(detail, expected_detail, "{at}");
                    assert_eq!(detail.expected_value.to_bits(), expected_detail.expected_value.to_bits());
                    assert_eq!(detail.found_value.to_bits(), expected_detail.found_value.to_bits());
                    if result.is_err() {
                        let mut retry_probe = Probe { f, calls: 0 };
                        let retry_ctx = core::ptr::from_mut(&mut retry_probe).cast();
                        let (mut retry, mut retry_work) = (vec![0.0; nc], vec![0.0; nw]);
                        let mut retry_len = usize::MAX;
                        // SAFETY: the fresh probe, count and disjoint vectors live through the call.
                        let without_detail = unsafe {
                            if adaptive {
                                $adaptive(Some($trampoline), retry_ctx, interval, tol, output(&mut retry), output(&mut retry_work), &raw mut retry_len, core::ptr::null_mut())
                            } else {
                                $fixed(Some($trampoline), retry_ctx, interval, output(&mut retry), output(&mut retry_work), core::ptr::null_mut())
                            }
                        };
                        assert_eq!(without_detail, status, "{at}");
                        assert_eq!(retry_probe.calls, probe.calls, "{at}");
                    }
                    if !status_ok { failures.push(format!("{at}: status/length {status}, {len}; core {result:?}")); }
                    if bits(&actual) != bits(&expected) { failures.push(format!("{at}: coefficient bits differ")); }
                    if probe.calls != calls || (!adaptive && result.is_ok() && probe.calls != nc) {
                        failures.push(format!("{at}: callback calls {} vs {calls}", probe.calls));
                    }
            Ok(())
        }
        fn probe_errors(failures: &mut Vec<String>) -> ReplayResult {
            for adaptive in [false, true] {
                for null in [false, true] {
                    let mut probe = Probe { f: named::<$t>("nan").ok_or("missing nan function")?, calls: 0 };
                    let (mut c, mut w) = ([0.0; 33], [0.0; 33]);
                    let mut len = usize::MAX;
                    let mut detail = filled_detail(0xA5);
                    let ctx = core::ptr::from_mut(&mut probe).cast();
                    let callback: unsafe extern "C" fn($t, *mut c_void) -> $t = $trampoline;
                    let f = (!null).then_some(callback);
                    let iv = RmChebInterval { a: -1.0, b: 1.0 };
                    // SAFETY: all buffers and the probe are live and exclusive.
                    let status = unsafe {
                        if adaptive {
                            $adaptive(f, ctx, iv, 0.001, output(&mut c), output(&mut w), &raw mut len, &raw mut detail)
                        } else {
                            $fixed(f, ctx, iv, output(&mut c), output(&mut w), &raw mut detail)
                        }
                    };
                    assert_eq!(detail.code, status);
                    assert_eq!(detail.set, 0);
                    if status != if null { 263 } else { 257 }
                        || probe.calls != usize::from(!null)
                    {
                        failures.push(format!(
                            "probe adaptive={adaptive} null={null}: {status}, calls {}",
                            probe.calls
                        ));
                    }
                }
            }
            Ok(())
        }
        }
    };
}
replay!(
    callbacks_f64,
    f64,
    "",
    trampoline,
    rm_cheb_from_fn,
    rm_cheb_from_fn_adaptive,
    $
);
replay!(
    callbacks_f32,
    f32,
    "_f32",
    trampoline_f32,
    rm_cheb_from_fn_f32,
    rm_cheb_from_fn_adaptive_f32,
    $
);
