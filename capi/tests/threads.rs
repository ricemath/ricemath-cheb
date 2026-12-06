//! Compare serial C results with calls from four threads.
use core::ffi::c_void;
use ricemath_cheb::Float;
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
unsafe extern "C" fn trampoline(t: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: each caller passes its exclusive live Probe<f64>.
    let probe = unsafe { &mut *ctx.cast::<Probe<f64>>() };
    probe.calls += 1;
    (probe.f)(t)
}
enum Call {
    Eval(Vec<f64>, f64),
    Roots(Vec<f64>, usize),
    From(usize, fn(f64) -> f64),
}
struct Case {
    routine: &'static str,
    row: usize,
    iv: RmChebInterval<f64>,
    call: Call,
}
type Answer = (i32, Vec<u64>, RmChebErrorDetail);
fn run(case: &Case) -> Answer {
    let mut detail = filled_detail(0xA5);
    let mut count = usize::MAX;
    let mut out = Vec::new();
    let status = match &case.call {
        Call::Eval(c, t) => {
            out.resize(1, 0.0);
            // SAFETY: the resized output and detail are live and disjoint.
            unsafe {
                rm_cheb_eval_series_on(case.iv, input(c), *t, out.as_mut_ptr(), &raw mut detail)
            }
        }
        Call::Roots(c, d) => {
            out.resize((*d).max(1), 0.0);
            let mut work = vec![0.0; (d * d + 2 * d).max(1)];
            // SAFETY: the buffers and scalar storage are live and disjoint.
            unsafe {
                rm_cheb_roots(
                    case.iv,
                    input(c),
                    output(&mut out),
                    output(&mut work),
                    &raw mut count,
                    &raw mut detail,
                )
            }
        }
        Call::From(n, f) => {
            out.resize(*n, 0.0);
            let mut work = vec![0.0; *n];
            let mut probe = Probe { f: *f, calls: 0 };
            // SAFETY: the buffers and scalar storage are live and disjoint.
            unsafe {
                rm_cheb_from_fn(
                    Some(trampoline),
                    core::ptr::from_mut(&mut probe).cast(),
                    case.iv,
                    output(&mut out),
                    output(&mut work),
                    &raw mut detail,
                )
            }
        }
    };
    let mut bits: Vec<_> = out.iter().map(|v| v.to_bits()).collect();
    bits.push(count as u64);
    (status, bits, detail)
}
fn input(s: &[f64]) -> RmChebSlice<f64> {
    RmChebSlice {
        ptr: if s.is_empty() {
            core::ptr::null()
        } else {
            s.as_ptr()
        },
        len: s.len(),
    }
}
type ThreadCases = (Vec<Case>, Vec<(&'static str, usize)>);
fn thread_cases() -> Result<ThreadCases, Box<dyn core::error::Error>> {
    let mut cases = Vec::new();
    let mut counts = Vec::new();
    for (routine, text) in [
        ("eval", include_str!("../../tests/fixtures/eval.tsv")),
        ("roots", include_str!("../../tests/fixtures/roots.tsv")),
        ("coeffs", include_str!("../../tests/fixtures/coeffs.tsv")),
    ] {
        // Reader and decimal input rule from capi/tests/replay.rs.
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let columns: Vec<_> = lines
            .next()
            .ok_or("missing fixture columns")?
            .1
            .split('\t')
            .collect();
        let start = cases.len();
        for (line, row) in lines {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), columns.len());
            let r: std::collections::BTreeMap<_, _> = columns.iter().copied().zip(fields).collect();
            let get = |name| r.get(name).copied().ok_or("missing fixture field");
            let number = |name| -> Result<f64, Box<dyn core::error::Error>> {
                Ok(get(name)?.parse::<f64>()?)
            };
            if routine == "coeffs" && get("kind")? != "second" {
                continue;
            }
            let call = if routine == "coeffs" {
                Call::From(
                    get("n")?.parse()?,
                    named(get("function")?).ok_or("unknown fixture function")?,
                )
            } else {
                let c = if get("coeffs")? == "-" {
                    Vec::new()
                } else {
                    get("coeffs")?
                        .split(',')
                        .map(str::parse)
                        .collect::<Result<Vec<_>, _>>()?
                };
                if routine == "eval" {
                    Call::Eval(c, number("t")?)
                } else {
                    Call::Roots(c, get("deg")?.parse()?)
                }
            };
            cases.push(Case {
                routine,
                row: line + 1,
                iv: RmChebInterval {
                    a: number("a")?,
                    b: number("b")?,
                },
                call,
            });
        }
        let count = cases.len() - start;
        assert!(count > 0);
        counts.push((routine, count));
        append_error_cases(&mut cases, routine)?;
    }
    Ok((cases, counts))
}

fn append_error_cases(
    cases: &mut Vec<Case>,
    routine: &'static str,
) -> Result<(), Box<dyn core::error::Error>> {
    for invalid in [false, true] {
        let c = if invalid { vec![1.0, 1.0] } else { Vec::new() };
        let call = match routine {
            "eval" => Call::Eval(c, 0.0),
            "roots" => Call::Roots(c, 1),
            _ => Call::From(c.len(), named("line").ok_or("missing line function")?),
        };
        let iv = if invalid {
            RmChebInterval { a: 2.0, b: 1.0 }
        } else {
            RmChebInterval { a: -1.0, b: 1.0 }
        };
        cases.push(Case {
            routine,
            row: 0,
            iv,
            call,
        });
    }
    Ok(())
}

#[test]
fn threads_match_serial() {
    let (cases, counts) = thread_cases().unwrap();
    // Build the reference in one thread, with separate writable storage.
    let expected = std::thread::scope(|s| {
        s.spawn(|| cases.iter().map(run).collect::<Vec<_>>())
            .join()
            .unwrap()
    });
    for (case, answer) in cases.iter().zip(&expected) {
        if case.row == 0 {
            assert_ne!(answer.0, 0, "{} error probe", case.routine);
        }
    }
    std::thread::scope(|s| {
        for offset in 0..4 {
            let (cases, expected) = (&cases, &expected);
            s.spawn(move || {
                for repeat in 0..5 {
                    for step in 0..cases.len() {
                        let i = (step + offset) % cases.len();
                        let case = &cases[i];
                        assert_eq!(
                            run(case),
                            expected[i],
                            "{} row {} thread {offset} repeat {repeat}",
                            case.routine,
                            case.row
                        );
                    }
                }
            });
        }
    });
    println!("thread rows {counts:?}; 4 threads x 5 repeats");
}

#[test]
fn code_moves_between_threads() {
    let code = std::thread::spawn(|| {
        // SAFETY: the null output is rejected before access.
        unsafe {
            rm_cheb_eval_series(
                input(&[1.0]),
                0.0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        }
    })
    .join()
    .unwrap();
    std::thread::spawn(move || {
        let mut out = 99.0;
        assert_eq!(
            // SAFETY: the empty input and scalar output are valid.
            unsafe { rm_cheb_eval_series(input(&[]), 0.0, &raw mut out, core::ptr::null_mut()) },
            261
        );
        assert_eq!(rm_cheb_error_kind(code), 7);
        assert_eq!(
            // SAFETY: the name is a static zero-terminated string.
            unsafe { core::ffi::CStr::from_ptr(rm_cheb_error_kind_name(code)) },
            c"null_pointer"
        );
        assert_eq!((code >> 8) - 1, 2);
    })
    .join()
    .unwrap();
}
